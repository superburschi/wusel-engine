// SPDX-License-Identifier: GPL-3.0-or-later

//! Bits from the highest to the lowest, and codes of different lengths.

#[derive(Clone)]
pub struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Bits<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Bits { data, pos: 0 }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    /// Less than nothing: more was read than there is (those bits were zeros).
    pub fn left(&self) -> isize {
        (self.data.len() * 8) as isize - self.pos as isize
    }

    /// The next bits without going on, at most 32.
    #[inline]
    pub fn peek(&self, n: u32) -> u32 {
        let byte = self.pos >> 3;
        let word = match self.data.get(byte..byte + 8) {
            Some(b) => u64::from_be_bytes(b.try_into().unwrap()),
            None => self.last_word(byte),
        };
        // (two steps: `n` may be 0)
        ((word << (self.pos & 7)) >> 1 >> (63 - n)) as u32
    }

    #[cold]
    fn last_word(&self, byte: usize) -> u64 {
        let mut b = [0; 8];
        let rest = self.data.get(byte..).unwrap_or(&[]);
        b[..rest.len()].copy_from_slice(rest);
        u64::from_be_bytes(b)
    }

    #[inline]
    pub fn read(&mut self, n: u32) -> u32 {
        let v = self.peek(n);
        self.pos += n as usize;
        v
    }

    /// With its sign.
    #[inline]
    pub fn signed(&mut self, n: u32) -> i32 {
        let v = self.read(n) as i32;
        (v << (32 - n)) >> (32 - n)
    }

    #[inline]
    pub fn bit(&mut self) -> bool {
        self.read(1) != 0
    }

    #[inline]
    pub fn skip(&mut self, n: usize) {
        self.pos += n;
    }

    /// The number of ones before the first zero (or of zeros before the first one, `stop`), at
    /// most `most`; the bit that ends them is read, too.
    pub fn unary(&mut self, stop: bool, most: u32) -> u32 {
        let mut n = 0;
        while n < most && self.bit() != stop {
            n += 1;
        }
        n
    }
}

/// A code of different lengths, as a table for the next bits and further ones for long codes.
pub struct Vlc {
    first: u32,
    /// The value and its length; a negative length: the start and the bits of another table.
    table: Vec<(i32, i8)>,
}

const NONE: (i32, i8) = (-1, 0);

impl Vlc {
    /// `codes`: the code, its length (0: there is none), the value.
    pub fn new(codes: impl IntoIterator<Item = (u32, u32, i16)>) -> Vlc {
        let codes: Vec<_> = codes.into_iter().filter(|c| c.1 > 0).collect();
        let first = codes.iter().map(|c| c.1).max().unwrap_or(1).min(9);
        let mut table = vec![NONE; 1 << first];
        for &(code, len, value) in codes.iter().filter(|c| c.1 <= first) {
            let at = (code as usize) << (first - len);
            table[at..at + (1 << (first - len))].fill((value as i32, len as i8));
        }
        for start in 0..1u32 << first {
            let more = |c: &&(u32, u32, i16)| c.1 > first && c.0 >> (c.1 - first) == start;
            let Some(bits) = codes.iter().filter(more).map(|c| c.1 - first).max() else { continue };
            let at = table.len();
            table.resize(at + (1 << bits), NONE);
            for &(code, len, value) in codes.iter().filter(more) {
                let rest = len - first;
                let i = at + (((code & ((1 << rest) - 1)) as usize) << (bits - rest));
                table[i..i + (1 << (bits - rest))].fill((value as i32, rest as i8));
            }
            table[start as usize] = (at as i32, -(bits as i8));
        }
        Vlc { first, table }
    }

    /// The values are the numbers of the codes.
    pub fn numbered<C: Copy + Into<u32>, L: Copy + Into<u32>>(codes: impl IntoIterator<Item = (C, L)>) -> Vlc {
        Vlc::new(codes.into_iter().enumerate().map(|(i, (c, l))| (c.into(), l.into(), i as i16)))
    }

    /// The codes follow each other in the order of their numbers, only their lengths are known.
    pub fn in_order(codes: impl IntoIterator<Item = (u8, i16)>) -> Vlc {
        let mut next = 0u64;
        Vlc::new(codes.into_iter().map(|(len, value)| {
            let code = next >> (32 - len);
            next += 1 << (32 - len);
            (code as u32, len as u32, value)
        }))
    }

    /// -1: no such code.
    #[inline]
    pub fn get(&self, b: &mut Bits) -> i32 {
        let (mut value, mut len) = self.table[b.peek(self.first) as usize];
        if len < 0 {
            b.skip(self.first as usize);
            (value, len) = self.table[value as usize + b.peek(-len as u32) as usize];
        }
        b.skip(len as usize);
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highest_first() {
        let mut b = Bits::new(&[0b1010_0110, 0xff, 0x01]);
        assert_eq!((b.read(0), b.read(1), b.read(2), b.signed(2)), (0, 1, 0b01, 0));
        assert_eq!((b.unary(false, 9), b.pos()), (2, 8));
        assert_eq!((b.peek(32), b.left()), (0xff01_0000, 16));
        b.skip(20);
        assert_eq!((b.read(32), b.left()), (0, -36));
    }

    #[test]
    fn short_and_long_codes() {
        // 1, 01, then 14 bits
        let v = Vlc::numbered([(1u32, 1u32), (1, 2), (1, 14), (0, 14)]);
        let mut b = Bits::new(&[0b1010_0000, 0, 0b0100_0000, 0, 0b0001_1100]);
        // 1 | 01 | fourteen zeros
        assert_eq!((v.get(&mut b), v.get(&mut b)), (0, 1));
        assert_eq!((v.get(&mut b), b.pos()), (3, 17));
        // nothing of the kind: it does not go on for ever, and says so
        let none = Vlc::numbered([(1u32, 1u32)]);
        assert_eq!(none.get(&mut Bits::new(&[0])), -1);
    }
}
