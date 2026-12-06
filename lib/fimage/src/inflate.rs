// SPDX-License-Identifier: AGPL-3.0-only
//! DEFLATE (RFC 1951) and zlib (RFC 1950), decoding only (TASK-051): for
//! `xtask` reading the playbook's PNGs. Feature `decode`: never in the image,
//! which carries no decoder for any outside format (FR-025).
//!
//! Written from the two RFCs alone (2026-12-05, the owner's choice: the
//! decoder before it followed a zlib-licensed reference decoder;
//! `docs/legal/decisions-2026-12-05.md` § 5.1). Each Huffman code becomes one
//! flat table indexed by the next bits of the stream (its longest code's
//! worth, least significant first), so a symbol is one look-up; the length
//! and distance bases are worked out from the rule RFC 1951 § 3.2.5 states
//! rather than copied out. Every block type and every check the formats have.

use alloc::vec::Vec;

/// The stream, read a bit at a time from each byte's least significant bit
/// (RFC 1951 § 3.1.1).
struct Bits<'a> {
    data: &'a [u8],
    /// Bits used so far.
    at: usize,
}

impl Bits<'_> {
    /// The next `n` bits (n ≤ 16) without using them; bits past the end
    /// read as zero (a code that needs them fails in `take`).
    fn peek(&self, n: u32) -> u32 {
        let first = self.at / 8;
        let mut word = 0u64;
        for k in 0..4 {
            if let Some(&b) = self.data.get(first + k) {
                word |= u64::from(b) << (8 * k);
            }
        }
        ((word >> (self.at % 8)) as u32) & ((1u32 << n) - 1)
    }

    /// The next `n` bits (n ≤ 16), used.
    fn take(&mut self, n: u32) -> Result<u32, &'static str> {
        if self.at + n as usize > self.data.len() * 8 {
            return Err("deflate: the stream ends too soon");
        }
        let v = self.peek(n);
        self.at += n as usize;
        Ok(v)
    }

    /// On to the next whole byte (a stored block's start).
    fn skip_to_byte(&mut self) {
        self.at = self.at.div_ceil(8) * 8;
    }
}

/// A Huffman code as a flat table: entry `i` is the symbol whose code is the
/// low `len` bits of `i` (`symbol << 4 | len`), 0 where no code fits.
struct Code {
    longest: u32,
    table: Vec<u32>,
}

/// The longest code DEFLATE allows (RFC 1951 § 3.2.7).
const LONGEST: usize = 15;

impl Code {
    /// The canonical code for these lengths (RFC 1951 § 3.2.2): shorter
    /// codes first, and within a length, in symbol order.
    fn new(lengths: &[u8]) -> Result<Code, &'static str> {
        let mut per_len = [0u32; LONGEST + 1];
        for &l in lengths {
            per_len[l as usize] += 1;
        }
        per_len[0] = 0;
        // More codes of a length than the bits can tell apart: not a code.
        let mut room = 1i64;
        for &n in &per_len[1..] {
            room = room * 2 - i64::from(n);
            if room < 0 {
                return Err("deflate: a Huffman code with more codes than fit");
            }
        }
        let mut next = [0u32; LONGEST + 1];
        let mut c = 0u32;
        for len in 1..=LONGEST {
            c = (c + per_len[len - 1]) << 1;
            next[len] = c;
        }
        let longest = (1..=LONGEST).rev().find(|&l| per_len[l] > 0).unwrap_or(0) as u32;
        let mut table = alloc::vec![0u32; 1 << longest];
        for (sym, &l) in lengths.iter().enumerate() {
            if l == 0 {
                continue;
            }
            let len = u32::from(l);
            let code = next[l as usize];
            next[l as usize] += 1;
            // The stream sends a code's first bit first, into the low bits.
            let low = code.reverse_bits() >> (32 - len);
            let entry = (sym as u32) << 4 | len;
            let mut i = low as usize;
            while i < table.len() {
                table[i] = entry;
                i += 1 << len;
            }
        }
        Ok(Code { longest, table })
    }

    /// The next symbol in the stream.
    fn read(&self, bits: &mut Bits) -> Result<u32, &'static str> {
        let entry = self.table[bits.peek(self.longest) as usize];
        let len = entry & 0xF;
        if len == 0 {
            return Err("deflate: bits that are no code's");
        }
        bits.take(len)?;
        Ok(entry >> 4)
    }
}

/// Each length or distance code's base and extra bits, by the rule of RFC
/// 1951 § 3.2.5: a code's base is the one before it plus the span the one
/// before it covered; the extra bits grow by one every four length codes
/// (after the first eight) and every two distance codes (after the first four).
struct Bases {
    len: [(u16, u8); 29],
    dist: [(u16, u8); 30],
}

impl Bases {
    fn new() -> Bases {
        let mut len = [(0u16, 0u8); 29];
        let mut base = 3u16;
        for (i, slot) in len.iter_mut().enumerate().take(28) {
            let extra = if i < 8 { 0 } else { (i as u8 - 4) / 4 };
            *slot = (base, extra);
            base += 1 << extra;
        }
        // The last length code stands for 258 alone (the longest match).
        len[28] = (258, 0);
        let mut dist = [(0u16, 0u8); 30];
        let mut base = 1u32;
        for (i, slot) in dist.iter_mut().enumerate() {
            let extra = if i < 4 { 0 } else { i as u8 / 2 - 1 };
            *slot = (base as u16, extra);
            base += 1 << extra;
        }
        Bases { len, dist }
    }
}

/// A stored block (RFC 1951 § 3.2.4): its length, that length's complement,
/// then the bytes as they are.
fn stored(bits: &mut Bits, out: &mut Vec<u8>) -> Result<(), &'static str> {
    bits.skip_to_byte();
    let n = bits.take(16)?;
    if bits.take(16)? != !n & 0xFFFF {
        return Err("deflate: a stored block's length and its check differ");
    }
    let from = bits.at / 8;
    let bytes = bits.data.get(from..from + n as usize).ok_or("deflate: the stream ends too soon")?;
    out.extend_from_slice(bytes);
    bits.at += n as usize * 8;
    Ok(())
}

/// The fixed codes (RFC 1951 § 3.2.6).
fn fixed() -> Result<(Code, Code), &'static str> {
    let mut lit = [0u8; 288];
    for (sym, l) in lit.iter_mut().enumerate() {
        *l = match sym {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            _ => 8,
        };
    }
    Ok((Code::new(&lit)?, Code::new(&[5u8; 30])?))
}

/// The order a dynamic block sends the code-length code's lengths in (RFC
/// 1951 § 3.2.7).
const LENGTH_ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

/// A dynamic block's codes, read from its header (RFC 1951 § 3.2.7).
fn dynamic(bits: &mut Bits) -> Result<(Code, Code), &'static str> {
    let lits = bits.take(5)? as usize + 257;
    let dists = bits.take(5)? as usize + 1;
    let lens = bits.take(4)? as usize + 4;
    if lits > 286 || dists > 30 {
        return Err("deflate: more codes than the format has");
    }
    let mut cl = [0u8; 19];
    for &sym in &LENGTH_ORDER[..lens] {
        cl[sym] = bits.take(3)? as u8;
    }
    let cl = Code::new(&cl)?;
    let mut lengths = Vec::with_capacity(lits + dists);
    while lengths.len() < lits + dists {
        let (value, times) = match cl.read(bits)? {
            l @ 0..=15 => (l as u8, 1),
            16 => (*lengths.last().ok_or("deflate: a repeat with nothing before it")?, 3 + bits.take(2)?),
            17 => (0, 3 + bits.take(3)?),
            _ => (0, 11 + bits.take(7)?),
        };
        if lengths.len() + times as usize > lits + dists {
            return Err("deflate: code lengths run past their count");
        }
        lengths.extend(core::iter::repeat_n(value, times as usize));
    }
    if lengths[256] == 0 {
        return Err("deflate: a block with no end-of-block code");
    }
    Ok((Code::new(&lengths[..lits])?, Code::new(&lengths[lits..])?))
}

/// A Huffman-coded block's literals and matches, to its end-of-block code.
fn coded(bits: &mut Bits, out: &mut Vec<u8>, lit: &Code, dist: &Code, b: &Bases) -> Result<(), &'static str> {
    loop {
        let sym = lit.read(bits)?;
        match sym {
            0..=255 => out.push(sym as u8),
            256 => return Ok(()),
            _ => {
                let &(base, extra) =
                    b.len.get(sym as usize - 257).ok_or("deflate: a length code the format doesn't have")?;
                let len = usize::from(base) + bits.take(u32::from(extra))? as usize;
                let d = dist.read(bits)?;
                let &(base, extra) =
                    b.dist.get(d as usize).ok_or("deflate: a distance code the format doesn't have")?;
                let back = usize::from(base) + bits.take(u32::from(extra))? as usize;
                if back > out.len() {
                    return Err("deflate: a match reaching back before the start");
                }
                // One byte at a time: a match may overlap what it writes.
                let from = out.len() - back;
                for k in 0..len {
                    let byte = out[from + k];
                    out.push(byte);
                }
            }
        }
    }
}

/// The bytes a raw deflate stream holds; and how many bytes of it were used.
pub fn inflate(data: &[u8]) -> Result<(Vec<u8>, usize), &'static str> {
    let mut bits = Bits { data, at: 0 };
    let bases = Bases::new();
    let mut out = Vec::new();
    loop {
        let last = bits.take(1)? == 1;
        match bits.take(2)? {
            0 => stored(&mut bits, &mut out)?,
            1 => {
                let (lit, dist) = fixed()?;
                coded(&mut bits, &mut out, &lit, &dist, &bases)?;
            }
            2 => {
                let (lit, dist) = dynamic(&mut bits)?;
                coded(&mut bits, &mut out, &lit, &dist, &bases)?;
            }
            _ => return Err("deflate: block type 3 is reserved"),
        }
        if last {
            return Ok((out, bits.at.div_ceil(8)));
        }
    }
}

/// RFC 1950's Adler-32: two sums modulo 65521, the second of the first.
pub fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let (mut a, mut b) = (1u32, 0u32);
    // 5552 bytes is the most both sums take before they could overflow a u32.
    for chunk in data.chunks(5552) {
        for &byte in chunk {
            a += u32::from(byte);
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    b << 16 | a
}

/// A zlib stream's bytes: its header, the deflate data, and its Adler-32 checked.
pub fn zlib(data: &[u8]) -> Result<Vec<u8>, &'static str> {
    let (&cmf, &flg) = (data.first().ok_or("zlib: empty")?, data.get(1).ok_or("zlib: no header")?);
    if cmf & 0x0F != 8 || cmf >> 4 > 7 {
        return Err("zlib: not deflate with a window of 32 KiB or less");
    }
    if (u16::from(cmf) << 8 | u16::from(flg)) % 31 != 0 {
        return Err("zlib: the header's check fails");
    }
    if flg & 0x20 != 0 {
        return Err("zlib: a preset dictionary, which PNG never uses");
    }
    let (out, used) = inflate(&data[2..])?;
    let sum = data.get(2 + used..2 + used + 4).ok_or("zlib: no Adler-32 at the end")?;
    if u32::from_be_bytes([sum[0], sum[1], sum[2], sum[3]]) != adler32(&out) {
        return Err("zlib: the Adler-32 doesn't match");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rule gives RFC 1951 § 3.2.5's own table, end to end.
    #[test]
    fn the_bases_are_the_rfcs() {
        let b = Bases::new();
        assert_eq!(b.len[0], (3, 0));
        assert_eq!(b.len[8], (11, 1));
        assert_eq!(b.len[27], (227, 5));
        assert_eq!(b.len[28], (258, 0));
        assert_eq!(b.dist[3], (4, 0));
        assert_eq!(b.dist[4], (5, 1));
        assert_eq!(b.dist[29], (24_577, 13));
    }

    /// A stored block (Python's `zlib.compress(b"hello", 0)`), and a block
    /// of the reserved type refused.
    #[test]
    fn a_stored_block_and_the_reserved_type() {
        let z = [0x78, 0x01, 0x01, 0x05, 0x00, 0xFA, 0xFF, b'h', b'e', b'l', b'l', b'o', 0x06, 0x2C, 0x02, 0x15];
        assert_eq!(zlib(&z).unwrap(), b"hello");
        let mut bad = z;
        bad[5] ^= 1; // the length's complement
        assert!(zlib(&bad).is_err());
        assert_eq!(inflate(&[0x07]), Err("deflate: block type 3 is reserved"));
    }

    /// Over-subscribed lengths are no code; an incomplete code reads what it has.
    #[test]
    fn a_code_with_too_many_short_codes_is_refused() {
        assert!(Code::new(&[1, 1, 1]).is_err());
        let one = Code::new(&[0, 1]).unwrap();
        let mut bits = Bits { data: &[0b10], at: 0 };
        assert_eq!(one.read(&mut bits), Ok(1));
        assert!(one.read(&mut bits).is_err(), "the 1 no code has");
    }
}
