// SPDX-License-Identifier: GPL-3.0-or-later

//! A number in the course of a match, minute by minute. Most numbers stay the same for many minutes,
//! and else they change a little: only the changes are kept, each in two or three bytes.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Track {
    /// The last change: when, and to what.
    minute: u32,
    value: u32,
    /// All changes one after the other: minutes since the one before, and by how much.
    steps: Vec<u8>,
}

/// Seven bits a byte, the lowest first; the highest bit says that more follow.
fn write(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// `None`: there is no more.
fn read(from: &mut &[u8]) -> Option<u64> {
    let mut n = 0;
    for shift in (0..64).step_by(7) {
        let (first, rest) = from.split_first()?;
        *from = rest;
        n |= u64::from(first & 0x7f) << shift;
        if first & 0x80 == 0 {
            return Some(n);
        }
    }
    None
}

impl Track {
    /// It is 0 before the first change. `minute` is never less than the last time.
    pub fn add(&mut self, minute: u32, value: u32) {
        if value == self.value {
            return;
        }
        let by = i64::from(value) - i64::from(self.value);
        write(&mut self.steps, minute.saturating_sub(self.minute).into());
        write(&mut self.steps, ((by << 1) ^ (by >> 63)) as u64);
        (self.minute, self.value) = (minute.max(self.minute), value);
    }

    /// The minute and the new value of each change, oldest first.
    pub fn changes(&self) -> impl Iterator<Item = (u32, u32)> {
        let (mut rest, mut minute, mut value) = (&self.steps[..], 0u32, 0i64);
        std::iter::from_fn(move || {
            let (later, by) = (read(&mut rest)?, read(&mut rest)?);
            minute = minute.saturating_add(later as u32);
            value += (by >> 1) as i64 ^ -((by & 1) as i64);
            Some((minute, value.clamp(0, u32::MAX.into()) as u32))
        })
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.steps.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_in_comes_out() {
        let all = [(0, 5), (1, 5), (2, 4), (3, 0), (90, u32::MAX), (91, 0), (100_000, 130)];
        let mut t = Track::default();
        all.iter().for_each(|(m, v)| t.add(*m, *v));
        assert_eq!(t.changes().collect::<Vec<_>>(), [(0, 5), (2, 4), (3, 0), (90, u32::MAX), (91, 0), (100_000, 130)]);
        assert_eq!(Track::default().changes().count(), 0);
        // (a file that was cut short ends earlier, and nothing worse)
        t.steps.truncate(4);
        assert_eq!(t.changes().count(), 2);
        t.steps = vec![0xff; 40];
        assert_eq!(t.changes().count(), 0);
    }

    #[test]
    fn it_needs_little() {
        let mut t = Track::default();
        (0..600).for_each(|m| t.add(m, 30 + m * 3 / 2));
        assert!(t.bytes() <= 1300, "{}", t.bytes());
    }
}
