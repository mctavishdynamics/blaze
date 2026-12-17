#![feature(allocator_api)]
#![allow(stable_features)]
//! blaze-cas rans.rs (33f197642) verbatim except the Vec import; round-trips many inputs.
mod rans {
use std::vec::Vec;
use core::alloc::Allocator;

const SCALE: u32 = 12;
const TOTAL: u32 = 1 << SCALE;
const LOWER: u32 = 1 << 15;
const UPPER: u32 = LOWER << 16;
const LANES: usize = 4;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    Allocation,
    Model,
    State,
    Length,
}

pub fn frequencies(input: &[u8]) -> [u32; 256] {
    let mut counts = [0u64; 256];
    input.iter().for_each(|&byte| counts[usize::from(byte)] += 1);
    let present = counts.iter().filter(|&&count| count != 0).count() as u128;
    let budget = u128::from(TOTAL) - present;
    let mut prefix = 0u128;
    let mut previous = 0;
    counts.map(|count| {
        if count == 0 {
            return 0;
        }
        prefix += u128::from(count);
        let apportioned = (prefix * budget / input.len() as u128) as u32;
        let frequency = 1 + apportioned - previous;
        previous = apportioned;
        frequency
    })
}

pub fn starts(frequencies: &[u32; 256]) -> [u32; 256] {
    let mut total = 0;
    frequencies.map(|frequency| {
        let start = total;
        total += frequency;
        start
    })
}

/// Empty input has no bytes. A constant stream stores just a count and symbol.
/// Other streams store the ascending (symbol, frequency) entries, four initial
/// decoder states, then the interleaved 16-bit renormalization words.
pub fn encode<A: Allocator>(input: &[u8], alloc: A) -> Result<Vec<u8, A>, Error> {
    if input.is_empty() {
        return Ok(Vec::new_in(alloc));
    }
    let frequencies = frequencies(input);
    let present = frequencies.iter().filter(|&&frequency| frequency != 0).count();
    let header = if present == 1 { 3 } else { 2 + present * 3 + LANES * 4 };
    let mut out = Vec::try_with_capacity_in(header, alloc).map_err(|_| Error::Allocation)?;
    out.extend_from_slice(&(present as u16).to_le_bytes());
    for (symbol, &frequency) in frequencies.iter().enumerate().filter(|&(_, &frequency)| frequency != 0) {
        out.push(symbol as u8);
        if present > 1 {
            out.extend_from_slice(&(frequency as u16).to_le_bytes());
        }
    }
    if present == 1 {
        return Ok(out);
    }
    out.resize(header, 0);
    let starts = starts(&frequencies);
    // A floor reciprocal may underestimate by one. Correct it after the
    // widening multiply so the four hot lanes need no integer division.
    let reciprocals = frequencies.map(|frequency| (1u64 << 32) / u64::from(frequency.max(1)));
    let mut states = [LOWER; LANES];
    for group in input.chunks(LANES).rev() {
        let mut words = [0u8; LANES * 2];
        let mut len = 0;
        let symbols: [usize; LANES] = core::array::from_fn(|lane| usize::from(group.get(lane).copied().unwrap_or(group[0])));
        let frequencies = symbols.map(|symbol| frequencies[symbol]);
        let starts = symbols.map(|symbol| starts[symbol]);
        let reciprocals = symbols.map(|symbol| reciprocals[symbol]);
        for lane in (0..group.len()).rev() {
            if states[lane] >= (UPPER >> SCALE) * frequencies[lane] {
                words[len..len + 2].copy_from_slice(&(states[lane] as u16).to_be_bytes());
                len += 2;
                states[lane] >>= 16;
            }
        }
        out.try_reserve(len).map_err(|_| Error::Allocation)?;
        out.extend_from_slice(&words[..len]);
        let advanced: [u32; LANES] = core::array::from_fn(|lane| {
            let (state, frequency) = (states[lane], frequencies[lane]);
            let quotient = ((u64::from(state) * reciprocals[lane]) >> 32) as u32;
            let remainder = state - quotient * frequency;
            let correction = u32::from(remainder >= frequency);
            ((quotient + correction) << SCALE) + remainder - correction * frequency + starts[lane]
        });
        states[..group.len()].copy_from_slice(&advanced[..group.len()]);
    }
    out[header..].reverse();
    for (bytes, state) in out[header - LANES * 4..header].chunks_exact_mut(4).zip(states) {
        bytes.copy_from_slice(&state.to_le_bytes());
    }
    Ok(out)
}

/// Decode into a slice of the exact original length. On error the slice may
/// contain a decoded prefix. Structural validation includes all final states
/// and exact consumption of the renormalization stream.
pub fn decode(input: &[u8], output: &mut [u8]) -> Result<(), Error> {
    if output.is_empty() {
        return if input.is_empty() { Ok(()) } else { Err(Error::Length) };
    }
    let present = usize::from(u16::from_le_bytes(*input.first_chunk::<2>().ok_or(Error::Length)?));
    if present == 1 {
        if input.len() != 3 {
            return Err(Error::Length);
        }
        output.fill(input[2]);
        return Ok(());
    }
    if !(2..=256).contains(&present) {
        return Err(Error::Model);
    }
    let header = 2 + present * 3 + LANES * 4;
    let (header_bytes, mut stream) = input.split_at_checked(header).ok_or(Error::Length)?;
    let mut frequencies = [0u32; 256];
    let mut symbols = [0u8; TOTAL as usize];
    let mut total = 0;
    let mut previous = None;
    for entry in header_bytes[2..header - LANES * 4].chunks_exact(3) {
        let symbol = entry[0];
        let frequency = u32::from(u16::from_le_bytes([entry[1], entry[2]]));
        if frequency == 0 || total + frequency > TOTAL || previous.is_some_and(|last| last >= symbol) {
            return Err(Error::Model);
        }
        previous = Some(symbol);
        frequencies[usize::from(symbol)] = frequency;
        symbols[total as usize..(total + frequency) as usize].fill(symbol);
        total += frequency;
    }
    if total != TOTAL {
        return Err(Error::Model);
    }
    let starts = starts(&frequencies);
    let mut states: [u32; LANES] = core::array::from_fn(|lane| {
        let at = header - LANES * 4 + lane * 4;
        u32::from_le_bytes(header_bytes[at..at + 4].try_into().expect("four state bytes"))
    });
    if states.iter().any(|state| !(LOWER..UPPER).contains(state)) {
        return Err(Error::State);
    }
    for group in output.chunks_mut(LANES) {
        let slots = states.map(|state| state & (TOTAL - 1));
        let decoded = slots.map(|slot| symbols[slot as usize]);
        let advanced: [u32; LANES] = core::array::from_fn(|lane| {
            let symbol = usize::from(decoded[lane]);
            frequencies[symbol] * (states[lane] >> SCALE) + slots[lane] - starts[symbol]
        });
        group.copy_from_slice(&decoded[..group.len()]);
        for lane in 0..group.len() {
            let mut state = advanced[lane];
            if state < LOWER {
                let (word, rest) = stream.split_first_chunk::<2>().ok_or(Error::Length)?;
                state = (state << 16) | u32::from(u16::from_le_bytes(*word));
                if state < LOWER {
                    return Err(Error::State);
                }
                stream = rest;
            }
            states[lane] = state;
        }
    }
    if !stream.is_empty() {
        return Err(Error::Length);
    }
    if states != [LOWER; LANES] {
        return Err(Error::State);
    }
    Ok(())
}

}
struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } }
fn fnv(b: &[u8]) -> u64 { b.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3)) }
fn stages() {
    let mut r = Rng(7);
    for case in 0..12u64 {
        let len = 1 + (r.next() % 40) as usize; let alpha = 2 + r.next() % 6;
        let input: Vec<u8> = (0..len).map(|_| (r.next() % alpha) as u8).collect();
        let f = rans::frequencies(&input); let st = rans::starts(&f);
        let fd: Vec<(usize, u32)> = f.iter().copied().enumerate().filter(|&(_, x)| x != 0).collect();
        let sd: Vec<u32> = fd.iter().map(|&(i, _)| st[i]).collect();
        let enc = rans::encode(&input, std::alloc::Global).unwrap();
        println!("case {case} len {len} in {input:?}\n  freq {fd:?}\n  starts {sd:?}\n  enc {enc:?}");
    }
}
fn main() {
    stages();
    let mut r = Rng(0x2545F4914F6CDD1D);
    let mut acc = 0u64; let mut fails = 0;
    for case in 0..3000u64 {
        let len = (r.next() % 3000) as usize;
        let alpha = 1 + r.next() % 256; let skew = r.next() % 4;
        let input: Vec<u8> = (0..len).map(|_| { let mut x = r.next() % alpha; for _ in 0..skew { x = x.min(r.next() % alpha); } x as u8 }).collect();
        let enc = match rans::encode(&input, std::alloc::Global) { Ok(e) => e, Err(e) => { println!("case {case} encode {e:?}"); fails += 1; continue } };
        let mut out = vec![0u8; len];
        let dec = rans::decode(&enc, &mut out);
        if dec.is_err() || out != input { fails += 1; if fails < 6 { println!("case {case} len {len} alpha {alpha} skew {skew}: decode {dec:?} same {}", out == input); } }
        acc = acc.rotate_left(9) ^ fnv(&enc) ^ enc.len() as u64;
    }
    println!("encoded digest {acc:016x} fails {fails}");
}
