//! Narrow-width integer ops (8/16/32-bit), one digest per op: x86-64 wrong-code regression.
use std::hint::black_box as bb;
fn mix(h: u64, v: u64) -> u64 { (h ^ v).wrapping_mul(0x100000001b3).rotate_left(5) }
macro_rules! ops { ($name:ident, $t:ty, $u:ty, $vals:expr) => {
    #[inline(never)] fn $name() {
        let vals: Vec<$t> = $vals;
        type F = fn($t, $t) -> u64;
        let table: &[(&str, F)] = &[
            ("add", |a, b| a.wrapping_add(b) as u64), ("sub", |a, b| a.wrapping_sub(b) as u64), ("mul", |a, b| a.wrapping_mul(b) as u64),
            ("div", |a, b| if b == 0 { 0 } else { a.wrapping_div(b) as u64 }), ("rem", |a, b| if b == 0 { 0 } else { a.wrapping_rem(b) as u64 }),
            ("and", |a, b| (a & b) as u64), ("or", |a, b| (a | b) as u64), ("xor", |a, b| (a ^ b) as u64),
            ("shl", |a, b| a.wrapping_shl(b as u32) as u64), ("shr", |a, b| a.wrapping_shr(b as u32) as u64),
            ("rotl", |a, b| a.rotate_left(b as u32) as u64), ("rotr", |a, b| a.rotate_right(b as u32) as u64),
            ("lt", |a, b| (a < b) as u64), ("le", |a, b| (a <= b) as u64), ("eq", |a, b| (a == b) as u64), ("ne", |a, b| (a != b) as u64),
            ("min", |a, b| a.min(b) as u64), ("max", |a, b| a.max(b) as u64), ("sat_add", |a, b| a.saturating_add(b) as u64), ("sat_sub", |a, b| a.saturating_sub(b) as u64),
            ("ovf_add", |a, b| a.overflowing_add(b).1 as u64), ("ovf_mul", |a, b| a.overflowing_mul(b).1 as u64), ("chk_sub", |a, b| a.checked_sub(b).map_or(7, |x| x as u64)),
            ("absdiff", |a, b| a.abs_diff(b) as u64), ("swap", |a, _| a.swap_bytes() as u64), ("rev", |a, _| a.reverse_bits() as u64),
            ("clz", |a, _| a.leading_zeros() as u64), ("ctz", |a, _| a.trailing_zeros() as u64), ("pop", |a, _| a.count_ones() as u64),
            ("not", |a, _| (!a) as u64), ("neg", |a, _| a.wrapping_neg() as u64), ("sext64", |a, _| a as i64 as u64), ("zext", |a, _| a as $u as u64),
            ("to_f64", |a, _| (a as f64).to_bits()), ("to_f32", |a, _| (a as f32).to_bits() as u64), ("be", |a, _| u64::from_le_bytes({ let mut x = [0u8; 8]; x[..core::mem::size_of::<$t>()].copy_from_slice(&a.to_be_bytes()); x })),
            ("mulhi", |a, b| ((a as i128 * b as i128) >> (8 * core::mem::size_of::<$t>())) as u64), ("pow2", |a, _| a.wrapping_pow(2) as u64),
            ("rem_euclid", |a, b| if b == 0 { 0 } else { a.wrapping_rem_euclid(b) as u64 }),
        ];
        for (name, f) in table { let mut h = 0u64; for &a in &vals { for &b in &vals { h = mix(h, f(bb(a), bb(b))); } } println!("{} {name:<10} {h:016x}", stringify!($t)); }
    }
} }
ops!(u8s, u8, u8, (0..=255u8).collect());
ops!(i8s, i8, u8, (-128..=127i8).collect());
ops!(u16s, u16, u16, (0..400u32).map(|i| (i.wrapping_mul(2654435761) >> 16) as u16).chain([0, 1, 0xff, 0x100, 0x7fff, 0x8000, 0xffff]).collect());
ops!(i16s, i16, u16, (0..400u32).map(|i| (i.wrapping_mul(2654435761) >> 16) as i16).chain([0, 1, -1, i16::MIN, i16::MAX, 255, -256]).collect());
ops!(u32s, u32, u32, (0..300u64).map(|i| (i.wrapping_mul(0x9E3779B97F4A7C15) >> 32) as u32).chain([0, 1, u32::MAX, 1 << 31, 0xffff]).collect());
ops!(i32s, i32, u32, (0..300u64).map(|i| (i.wrapping_mul(0x9E3779B97F4A7C15) >> 32) as i32).chain([0, 1, -1, i32::MIN, i32::MAX]).collect());
fn main() { u8s(); i8s(); u16s(); i16s(); u32s(); i32s(); }
