// SPDX-License-Identifier: GPL-3.0-or-later

//! Tables that are asked thousands of times for every picture. What is in them comes from nobody who
//! would choose it to make them slow.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

/// For numbers of which there are thousands in every picture.
#[derive(Default)]
pub struct Quick(u64);

impl Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }

    fn write(&mut self, bytes: &[u8]) {
        let (whole, rest) = bytes.as_chunks::<8>();
        whole.iter().for_each(|b| self.write_u64(u64::from_le_bytes(*b)));
        if !rest.is_empty() {
            let last = rest.iter().fold(rest.len() as u64, |last, b| last << 8 | u64::from(*b));
            self.write_u64(last);
        }
    }

    fn write_u8(&mut self, number: u8) {
        self.write_u64(number.into());
    }

    fn write_u32(&mut self, number: u32) {
        self.write_u64(number.into());
    }

    fn write_i32(&mut self, number: i32) {
        self.write_u64(number as u64);
    }

    fn write_usize(&mut self, number: usize) {
        self.write_u64(number as u64);
    }

    fn write_isize(&mut self, number: isize) {
        self.write_u64(number as u64);
    }

    fn write_u64(&mut self, number: u64) {
        self.0 = (self.0.rotate_left(5) ^ number).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

pub type Table<K, V> = HashMap<K, V, BuildHasherDefault<Quick>>;
pub type Known<K> = HashSet<K, BuildHasherDefault<Quick>>;
