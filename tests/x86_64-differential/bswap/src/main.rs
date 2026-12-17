//! Byte-swap / to_be_bytes lowering at every width (x86-64 wrong-code regression).
use std::hint::black_box as bb;
#[inline(never)] fn be16(x: u32) -> [u8; 2] { (x as u16).to_be_bytes() }
#[inline(never)] fn be16w(x: u16) -> [u8; 2] { x.to_be_bytes() }
#[inline(never)] fn sw16(x: u16) -> u16 { x.swap_bytes() }
#[inline(never)] fn sw16i(x: i16) -> i16 { x.swap_bytes() }
#[inline(never)] fn sw16z(x: u16) -> u64 { x.swap_bytes() as u64 }
#[inline(never)] fn be32(x: u32) -> [u8; 4] { x.to_be_bytes() }
#[inline(never)] fn sw32(x: u32) -> u32 { x.swap_bytes() }
#[inline(never)] fn be64(x: u64) -> [u8; 8] { x.to_be_bytes() }
#[inline(never)] fn be128(x: u128) -> [u8; 16] { x.to_be_bytes() }
#[inline(never)] fn le16(x: u16) -> [u8; 2] { x.to_le_bytes() }
#[inline(never)] fn from_be16(b: [u8; 2]) -> u16 { u16::from_be_bytes(b) }
#[inline(never)] fn into_slice(st: u32, words: &mut [u8; 8], len: usize) { words[len..len + 2].copy_from_slice(&(st as u16).to_be_bytes()); }
#[inline(never)] fn rot16(x: u16) -> u16 { x.rotate_left(8) }
#[inline(never)] fn rev16(x: u16) -> u16 { x.reverse_bits() }
fn main() {
    for &x in &[0x1234u32, 0xabcd_ef01, 0x8000_00ff, 0xffff, 0x0102] {
        let w = x as u16;
        let mut words = [0u8; 8]; into_slice(bb(x), &mut words, bb(2));
        println!("{x:08x}: be16 {:02x?} be16w {:02x?} sw16 {:04x} sw16i {:04x} sw16z {:x} be32 {:02x?} sw32 {:08x} be64 {:02x?} le16 {:02x?} from_be16 {:04x} slice {:02x?} rot16 {:04x} rev16 {:04x}",
            be16(bb(x)), be16w(bb(w)), sw16(bb(w)), sw16i(bb(w as i16)), sw16z(bb(w)), be32(bb(x)), sw32(bb(x)), be64(bb(x as u64 * 0x1_0000_0001)),
            le16(bb(w)), from_be16(bb([0x12, 0x34])), words, rot16(bb(w)), rev16(bb(w)));
        println!("   be128 {:02x?}", be128(bb((x as u128) << 70 | x as u128)));
    }
}
