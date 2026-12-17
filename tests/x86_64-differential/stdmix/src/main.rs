//! Broad deterministic std/codegen differential probe. Each section prints a digest; compare with rustc.
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque, BinaryHeap};
use std::fmt::Write as _;
use std::hash::{Hash, Hasher, BuildHasher};

struct Fnv(u64);
impl Hasher for Fnv { fn finish(&self) -> u64 { self.0 } fn write(&mut self, b: &[u8]) { for &x in b { self.0 = (self.0 ^ x as u64).wrapping_mul(0x100000001b3); } } }
#[derive(Clone, Copy, Default)] struct FnvB;
impl BuildHasher for FnvB { type Hasher = Fnv; fn build_hasher(&self) -> Fnv { Fnv(0xcbf29ce484222325) } }
fn dig<T: Hash + ?Sized>(t: &T) -> u64 { let mut h = FnvB.build_hasher(); t.hash(&mut h); h.finish() }

struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } }

#[inline(never)] fn ints(r: &mut Rng) -> u64 {
    let mut acc = 0u64;
    for _ in 0..20000 {
        let (a, b) = (r.next(), r.next() | 1);
        let (x, y) = (a as i64, (b as i64) | 1);
        let (p, q) = (a as u32, (b as u32) | 1);
        let (s, t) = (a as i8, (b as i8) | 1);
        let parts = [a / b, a % b, a.wrapping_mul(b), a.rotate_left((b % 64) as u32), a.leading_zeros() as u64,
            a.trailing_zeros() as u64, a.count_ones() as u64, a.swap_bytes(), a.reverse_bits(),
            x.wrapping_div(y) as u64, x.wrapping_rem(y) as u64, (x >> (b % 64)) as u64, x.signum() as u64,
            (p / q) as u64, (p % q) as u64, p.wrapping_mul(q) as u64, (s.wrapping_div(t)) as u64, (s.wrapping_rem(t)) as u64,
            a.checked_add(b).unwrap_or(7), a.saturating_sub(b), x.saturating_mul(y) as u64, a.overflowing_add(b).1 as u64,
            (a as u128 * b as u128 >> 64) as u64, (x as i128 * y as i128 >> 64) as u64, a.min(b), x.max(y) as u64,
            x.abs_diff(y), (a as u16).wrapping_pow(3) as u64, a.isqrt(), (x.rem_euclid(y)) as u64, x.div_euclid(y) as u64];
        for (i, v) in parts.iter().enumerate() { acc = acc.rotate_left(5) ^ v.wrapping_add(i as u64); }
    }
    acc
}
#[inline(never)] fn wide(r: &mut Rng) -> u64 {
    let mut acc = 0u128;
    for _ in 0..5000 {
        let a = (r.next() as u128) << 64 | r.next() as u128; let b = ((r.next() as u128) << (r.next() % 100)) | 1;
        let (x, y) = (a as i128, b as i128);
        let parts = [a / b, a % b, a.wrapping_mul(b), a << (b % 128), a >> (b % 128), (x >> (b % 128)) as u128,
            x.wrapping_div(y) as u128, x.wrapping_rem(y) as u128, a.leading_zeros() as u128, a.count_ones() as u128,
            (a as f64).to_bits() as u128, (x as f64).to_bits() as u128, ((a >> 3) as f32).to_bits() as u128, (a > b) as u128, (x < y) as u128];
        for v in parts { acc = acc.rotate_left(7) ^ v; }
        let s = format!("{a}{x}{b:x}{y:o}"); acc ^= dig(&s) as u128;
        acc ^= s.parse::<u128>().map(|_| 1).unwrap_or(2);
        acc ^= a.to_string().parse::<u128>().unwrap() ^ a;
    }
    (acc ^ acc >> 64) as u64
}
#[inline(never)] fn floats(r: &mut Rng) -> u64 {
    let mut acc = 0u64;
    for _ in 0..20000 {
        let a = f64::from_bits(r.next()); let b = (r.next() >> 11) as f64 / (1u64 << 30) as f64 - 4096.0;
        let c = b as f32; let d = (r.next() % 2000) as f64 / 7.0 - 100.0;
        let v = [a + b, b * d, b / d, d.sqrt(), d.abs().sqrt(), d.floor(), d.ceil(), d.round(), d.trunc(), d.mul_add(b, 0.5), b.rem_euclid(3.0), b % d,
            b.min(d), b.max(d), (c * 3.1).sqrt() as f64, (c / 7.0) as f64, b.copysign(-d), (d as i32) as f64, (b as u8) as f64, (a as i64) as f64,
            (d as f32).round() as f64, b.powi(3), b.clamp(-1.0, 1.0), d.fract(), b.to_radians(), (b == d) as u8 as f64, (a.is_nan()) as u8 as f64];
        for x in v { acc = acc.rotate_left(3) ^ x.to_bits(); }
        acc ^= dig(&format!("{b} {d:.3} {c:e} {:?}", a.is_finite())) ;
        acc ^= format!("{b}").parse::<f64>().unwrap().to_bits() ^ b.to_bits();
    }
    acc
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Shape { Dot, Seg(i32, i32), Poly { pts: Vec<(i16, i16)>, name: String }, Nest(Box<Shape>) }
trait Area { fn area(&self) -> i64; fn name(&self) -> String { "?".into() } }
impl Area for Shape { fn area(&self) -> i64 { match self { Shape::Dot => 0, Shape::Seg(a, b) => (*a as i64 - *b as i64).abs(), Shape::Poly { pts, .. } => pts.iter().map(|&(x, y)| x as i64 * y as i64).sum(), Shape::Nest(b) => 2 * b.area() } } }
impl Area for u8 { fn area(&self) -> i64 { *self as i64 } fn name(&self) -> String { format!("u8:{self}") } }
#[inline(never)] fn data(r: &mut Rng) -> u64 {
    let mut shapes: Vec<Shape> = (0..3000).map(|i| match r.next() % 4 { 0 => Shape::Dot, 1 => Shape::Seg(r.next() as i32, r.next() as i32),
        2 => Shape::Poly { pts: (0..r.next() % 6).map(|_| (r.next() as i16, r.next() as i16)).collect(), name: format!("p{i}") }, _ => Shape::Nest(Box::new(Shape::Seg(i, -i))) }).collect();
    let mut acc = dig(&shapes);
    shapes.sort(); acc ^= dig(&shapes).rotate_left(1);
    shapes.sort_by_key(|s| std::cmp::Reverse(s.area())); acc ^= dig(&shapes.iter().map(|s| s.area()).collect::<Vec<_>>());
    shapes.dedup(); acc ^= shapes.len() as u64;
    let dyns: Vec<Box<dyn Area>> = vec![Box::new(Shape::Seg(3, 9)), Box::new(7u8), Box::new(Shape::Nest(Box::new(Shape::Dot)))];
    acc ^= dig(&dyns.iter().map(|d| (d.area(), d.name())).collect::<Vec<_>>());
    let mut hm: HashMap<u64, Vec<u32>, FnvB> = HashMap::default(); let mut bt = BTreeMap::new(); let mut hs: HashSet<String> = HashSet::new();
    let mut dq = VecDeque::new(); let mut heap = BinaryHeap::new();
    for i in 0..20000u32 { let k = r.next() % 997; hm.entry(k).or_default().push(i); *bt.entry(k as i16 - 500).or_insert(0u64) += i as u64;
        if i % 3 == 0 { hs.insert(format!("{k:04}")); } if i % 2 == 0 { dq.push_front(i) } else { dq.push_back(i) } if dq.len() > 100 { dq.pop_back(); }
        heap.push((k, i)); if heap.len() > 50 { heap.pop(); } }
    let mut keys: Vec<_> = hm.iter().map(|(k, v)| (*k, v.len(), v.iter().sum::<u32>())).collect(); keys.sort();
    acc ^= dig(&keys) ^ dig(&bt) ^ dig(&dq) ^ dig(&heap.into_sorted_vec());
    let mut hv: Vec<_> = hs.into_iter().collect(); hv.sort(); acc ^= dig(&hv);
    acc ^= dig(&bt.range(-100..100).map(|(k, v)| k * 3 + *v as i16).collect::<Vec<_>>());
    acc
}
#[inline(never)] fn strings(r: &mut Rng) -> u64 {
    let mut s = String::new();
    for i in 0..3000 { let c = char::from_u32((r.next() % 0x2fff) as u32).unwrap_or('x'); write!(s, "{c}{i:>5}|{:08.3}|{:<4}|{:#x}|", i as f32 / 3.0, i % 7, i).unwrap(); }
    let up = s.to_uppercase(); let lo = s.to_lowercase();
    let words: Vec<&str> = s.split('|').filter(|w| !w.trim().is_empty()).collect();
    let rev: String = s.chars().rev().collect();
    let mut acc = dig(&s) ^ dig(&up).rotate_left(1) ^ dig(&lo).rotate_left(2) ^ dig(&words).rotate_left(3) ^ dig(&rev);
    acc ^= s.find("2999").unwrap_or(0) as u64 ^ (s.matches('1').count() as u64) << 20 ^ s.replace("00", "+").len() as u64;
    acc ^= dig(&s.char_indices().filter(|(_, c)| c.is_alphabetic()).map(|(i, _)| i).sum::<usize>());
    acc ^= dig(&s.bytes().fold(0u32, |a, b| a.wrapping_mul(31) ^ b as u32));
    acc ^= dig(&format!("{:?} {:>10.2e} {:+} {:5}|{:^9}|", "q\"\n\u{7f}", 12345.678f64, -0i32, true, "mid"));
    acc ^= dig(&String::from_utf8_lossy(&[0xff, b'a', 0xe2, 0x82]).into_owned());
    acc
}
#[inline(never)] fn slices(r: &mut Rng) -> u64 {
    let mut v: Vec<u32> = (0..50000).map(|_| r.next() as u32 % 100000).collect();
    let mut acc = v.iter().map(|&x| x as u64).sum::<u64>();
    v.sort_unstable(); acc ^= dig(&v[..100]) ^ v.binary_search(&5000).unwrap_or_else(|e| e) as u64;
    v.reverse(); v.rotate_left(777); acc ^= dig(&v[1000..1100]);
    let w: Vec<u64> = v.chunks(7).map(|c| c.iter().fold(1u64, |a, &x| a.wrapping_mul(x as u64)) ^ c.len() as u64).collect(); acc ^= dig(&w);
    acc ^= dig(&v.windows(3).filter(|w| w[0] < w[1] && w[1] < w[2]).count());
    let mut bytes = vec![0u8; 4097]; for (i, b) in bytes.iter_mut().enumerate() { *b = (i * 7 % 251) as u8; }
    let mut copy = bytes.clone(); copy.copy_within(10..3000, 5); acc ^= dig(&copy);
    acc ^= dig(&bytes.iter().position(|&b| b == 250)) ^ dig(&(bytes == copy)) ^ dig(&bytes.cmp(&copy));
    acc ^= dig(&v.iter().zip(w.iter()).map(|(a, b)| *a as u64 ^ b).max());
    acc ^= dig(&std::mem::size_of::<Option<Box<u8>>>()) ^ dig(&std::mem::size_of::<Shape>());
    acc
}
#[inline(never)] fn control(r: &mut Rng) -> u64 {
    let mut acc = 0u64;
    std::panic::set_hook(Box::new(|_| {}));
    let res = std::panic::catch_unwind(|| { let v: Vec<u8> = Vec::new(); v[3] });
    acc ^= res.is_err() as u64;
    for i in 0..50u64 { let x = r.next(); let rr = std::panic::catch_unwind(|| if x % 5 == 0 { panic!("p{i}") } else { x / (i + 1) });
        acc = acc.rotate_left(1) ^ rr.unwrap_or(99); }
    let _ = std::panic::take_hook();
    let mut f: Vec<Box<dyn Fn(u64) -> u64>> = Vec::new(); for k in 0..10u64 { f.push(Box::new(move |x| x.wrapping_mul(k + 1) ^ k)); }
    acc ^= f.iter().fold(1u64, |a, g| g(a));
    let it = (0..1000u64).filter(|x| x % 3 != 0).map(|x| x * x).take_while(|&x| x < 500000).step_by(3).enumerate().map(|(i, x)| i as u64 ^ x);
    acc ^= it.sum::<u64>();
    let lbl = 'o: loop { for i in 0.. { if i * i > 1000 { break 'o i; } } }; acc ^= lbl;
    acc ^= dig(&(1..=20u64).map(|n| (1..=n).product::<u64>() % 1_000_007).collect::<Vec<_>>());
    acc
}
fn main() {
    let mut r = Rng(0x9e3779b97f4a7c15);
    println!("ints    {:016x}", ints(&mut r));
    println!("wide    {:016x}", wide(&mut r));
    println!("floats  {:016x}", floats(&mut r));
    println!("data    {:016x}", data(&mut r));
    println!("strings {:016x}", strings(&mut r));
    println!("slices  {:016x}", slices(&mut r));
    println!("control {:016x}", control(&mut r));
}
