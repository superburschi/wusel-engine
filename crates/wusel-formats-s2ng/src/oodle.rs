// SPDX-License-Identifier: GPL-3.0-or-later

//! The packing of the sections of model files: sizes, literals and distances from
//! adaptive models through a range decoder.

use crate::{Error, Result, u32_at};

const BLOCK: usize = 12;
/// The borders of a model's table go up to this.
const WHOLE: u32 = 0x4000;

/// Unpacks a section of `size` bytes, whose three parts end at `ends[0]`, `ends[1]` and `size`.
pub fn unpack(packed: &[u8], ends: [usize; 2], size: usize) -> Result<Vec<u8>> {
    if packed.is_empty() {
        return Ok(vec![0; size]);
    }
    let ends = [ends[0], ends[1], size];
    if packed.len() < 3 * BLOCK || !ends.is_sorted() {
        return Err(Error::Damaged("packed section too short"));
    }
    // A byte put out costs input, if little: more than this no input makes
    if size / 0x4000 > packed.len() {
        return Err(Error::Damaged("packed section too large"));
    }
    let mut out = Vec::with_capacity(size);
    let mut input = Range::new(packed, 3 * BLOCK);
    for (block, end) in packed.chunks_exact(BLOCK).zip(ends) {
        if out.len() < end {
            Part::new(block)?.unpack(&mut input, &mut out, end)?;
        }
    }
    Ok(out)
}

struct Range<'a> {
    data: &'a [u8],
    at: usize,
    number: u32,
    width: u32,
}

impl<'a> Range<'a> {
    fn new(data: &'a [u8], at: usize) -> Range<'a> {
        let number = u32::from(data.get(at).copied().unwrap_or(0) >> 1);
        Range { data, at, number, width: 0x80 }
    }

    fn byte(&self, at: usize) -> u32 {
        self.data.get(at).copied().unwrap_or(0).into()
    }

    /// Where the number stands within `whole`, and the width of one of it.
    fn look(&mut self, whole: u32) -> (u32, u32) {
        while self.width <= 0x80_0000 {
            let next = (self.byte(self.at) & 1) << 7 | self.byte(self.at + 1) >> 1;
            self.number = self.number << 8 | next;
            self.at += 1;
            self.width <<= 8;
        }
        let one = self.width / whole;
        ((self.number / one).min(whole - 1), one)
    }

    fn take(&mut self, one: u32, from: u32, width: u32, whole: u32) {
        // Broken input only: the number is always within the width
        self.number = self.number.wrapping_sub(one * from);
        self.width = if from + width < whole { one * width } else { self.width - one * from };
    }

    /// A number below `whole`, all equally likely.
    fn plain(&mut self, whole: u32) -> u32 {
        let (x, one) = self.look(whole);
        self.take(one, x, 1, whole);
        x
    }
}

/// Symbols with their weights. Number 0 stands for "one not seen yet".
struct Weights {
    room: usize,
    weights: Vec<u32>,
    values: Vec<u32>,
    /// Lower borders of the entries known when the table was made
    borders: Vec<u32>,
    total: u32,
    step: u32,
    next_table: u32,
    halve: u32,
    largest_step: u32,
}

impl Weights {
    fn new(limit: u32, room: u32) -> Weights {
        let halve = (32 * limit).clamp(256, 15160);
        Weights {
            room: room as usize,
            weights: vec![4],
            values: vec![0],
            borders: vec![0],
            total: 4,
            step: 4,
            next_table: 8,
            halve,
            largest_step: if limit > 64 { (2 * limit).min(halve / 2 - 32) } else { 128 },
        }
    }

    /// The next symbol; one not seen yet is below `below`.
    fn next(&mut self, input: &mut Range, below: u32) -> Result<u32> {
        if self.total >= self.next_table {
            if self.next_table >= self.halve {
                self.halve();
            }
            self.make_table();
        }
        let (x, one) = input.look(WHOLE);
        let entry = self.borders.partition_point(|&border| border <= x) - 1;
        let from = self.borders[entry];
        let to = self.borders.get(entry + 1).copied().unwrap_or(WHOLE);
        input.take(one, from, to - from, WHOLE);
        self.weights[entry] += 1;
        self.total += 1;
        if entry > 0 {
            return Ok(self.values[entry]);
        }
        // Not in the table: perhaps one that came after it
        let known = self.borders.len();
        let later = (self.weights.len() - known) as u32;
        if later > 0 && input.plain(2) == 1 {
            let entry = known + input.plain(later) as usize;
            self.weights[entry] += 2;
            self.total += 2;
            return Ok(self.values[entry]);
        }
        if self.weights.len() > self.room {
            return Err(Error::Damaged("too many symbols in a packed section"));
        }
        let value = input.plain(below);
        self.weights.push(2);
        self.values.push(value);
        self.total += 2;
        if self.weights.len() == self.room + 1 {
            self.total -= self.weights[0];
            self.weights[0] = 0;
        }
        Ok(value)
    }

    fn make_table(&mut self) {
        let factor = 0x2_0000 / self.total;
        self.borders.clear();
        let mut border = 0;
        for weight in &self.weights {
            self.borders.push(border);
            border += weight * factor / 8;
        }
        if self.step > self.largest_step / 2 {
            self.next_table = self.total + self.largest_step;
        } else {
            self.step *= 2;
            self.next_table = self.total + self.step;
        }
    }

    fn halve(&mut self) {
        self.weights.iter_mut().for_each(|weight| *weight /= 2);
        let mut entry = 1;
        while entry < self.weights.len() {
            if self.weights[entry] == 0 {
                self.weights.swap_remove(entry);
                self.values.swap_remove(entry);
            } else {
                entry += 1;
            }
        }
        let last = self.weights.len() - 1;
        if last > 0 {
            let largest = self.weights[1..].iter().max().copied();
            let at = (1..last).find(|&i| Some(self.weights[i]) == largest);
            if let Some(at) = at {
                self.weights.swap(at, last);
                self.values.swap(at, last);
            }
        }
        if self.weights.len() <= self.room && self.weights[0] == 0 {
            self.weights[0] = 1;
        }
        self.total = self.weights.iter().sum();
    }
}

const SIZES: usize = 65;
const LONG: [usize; 4] = [128, 192, 256, 512];

struct Part {
    reach: u32,
    literal_values: u32,
    low_values: u32,
    sizes: Vec<Weights>,
    literals: [Weights; 4],
    low: Weights,
    high: Weights,
    mid: Vec<Weights>,
}

impl Part {
    fn new(block: &[u8]) -> Result<Part> {
        let damaged = Error::Damaged("packed section with a wrong beginning");
        let (Some(a), Some(b)) = (u32_at(block, 0), u32_at(block, 4)) else { return Err(damaged) };
        let (literal_values, reach) = (a & 0x1FF, a >> 9);
        let (literal_room, high_room) = (b & 0x1FF, b >> 19);
        if literal_values == 0 {
            return Err(damaged);
        }
        let low = (reach + 1).min(4);
        let mid = (reach / 4 + 1).min(256);
        let high = reach / 1024 + 1;
        // The four counts are for the largest sizes first
        let size_room = |last: usize| u32::from(block[11 - (last / 16).min(3)]);
        Ok(Part {
            reach,
            literal_values,
            low_values: low,
            sizes: (0..SIZES).map(|last| Weights::new(64, size_room(last))).collect(),
            literals: [(); 4].map(|_| Weights::new(literal_values - 1, literal_room)),
            low: Weights::new(low - 1, low),
            high: Weights::new(high - 1, high_room + 1),
            mid: (0..high).map(|_| Weights::new(mid - 1, mid)).collect(),
        })
    }

    fn unpack(&mut self, input: &mut Range, out: &mut Vec<u8>, end: usize) -> Result<()> {
        let start = out.len();
        let mut last = 0;
        while out.len() < end {
            let size = self.sizes[last].next(input, SIZES as u32)? as usize;
            last = size;
            if size == 0 {
                let model = &mut self.literals[out.len() % 4];
                out.push(model.next(input, self.literal_values)? as u8);
                continue;
            }
            let count = if size > 60 { LONG[size - 61] } else { size + 1 };
            let reach = self.reach.min((out.len() - start) as u32);
            let low = self.low.next(input, self.low_values)?;
            let high = self.high.next(input, reach / 1024 + 1)?;
            let mid = self.mid.get_mut(high as usize);
            let mid = mid.ok_or(Error::Damaged("copy from too far in a packed section"))?;
            let mid = mid.next(input, (reach / 4 + 1).min(256))?;
            let distance = (high * 1024 + mid * 4 + low + 1) as usize;
            if distance > out.len() || count > end - out.len() {
                return Err(Error::Damaged("copy past the borders of a packed section"));
            }
            for _ in 0..count {
                out.push(out[out.len() - distance]);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_broken() {
        assert!(unpack(&[], [0, 0], 0).unwrap().is_empty());
        assert!(unpack(&[1; 35], [0, 0], 10).is_err());
        assert!(unpack(&[1; 100], [5, 2], 10).is_err());
        assert!(unpack(&[1; 100], [0, 0], usize::MAX).is_err());
        // Whatever the input: an answer, no panic
        let mut state = 1u32;
        for _ in 0..3000 {
            let mut random = || {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 24) as u8
            };
            let mut data: Vec<u8> = (0..200).map(|_| random()).collect();
            for block in 0..3 {
                // Mostly the usual sizes, or nothing gets far
                if random() < 200 {
                    data[block * 12..][..4].copy_from_slice(&(256u32 | 262_143 << 9).to_le_bytes());
                }
            }
            let _ = unpack(&data, [100, 1000], 3000);
        }
    }
}
