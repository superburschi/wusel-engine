// SPDX-License-Identifier: GPL-3.0-or-later

//! A quick hash for the keys of our own caches.

use std::hash::{BuildHasherDefault, Hasher};

/// Letters are looked up some thousand times for every picture. The usual hash withstands people who mean harm and
/// takes several times as long.
#[derive(Clone, Copy, Default)]
pub struct Quick(u64);

pub type Quickly = BuildHasherDefault<Quick>;

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b.into());
        }
    }

    fn write_u8(&mut self, x: u8) {
        self.write_u64(x.into());
    }

    fn write_u32(&mut self, x: u32) {
        self.write_u64(x.into());
    }

    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }
}
