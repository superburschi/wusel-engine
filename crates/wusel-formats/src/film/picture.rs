// SPDX-License-Identifier: GPL-3.0-or-later

//! What decoders keep of a picture, and how they read around its edges.

/// One plane, whole blocks of 16 (8 for the colours).
#[derive(Clone, Default)]
pub struct Plane {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl Plane {
    pub fn new(width: usize, height: usize, value: u8) -> Plane {
        Plane { width, height, data: vec![value; width * height] }
    }

    /// `W` pixels of each of `H` rows from `x`, `y` on; outside of the picture its edge goes on.
    #[inline]
    pub fn part<const W: usize, const H: usize>(&self, x: i32, y: i32) -> [[u8; W]; H] {
        self.part_of(self.width, self.height, x, y)
    }

    /// The same of its first `w` x `h` pixels: those behind them are not used.
    #[inline]
    pub fn part_of<const W: usize, const H: usize>(&self, w: usize, h: usize, x: i32, y: i32) -> [[u8; W]; H] {
        let mut to = [[0; W]; H];
        let (w, h) = (w as i32, h as i32);
        if x >= 0 && y >= 0 && x + W as i32 <= w && y + H as i32 <= h {
            let from = &self.data[y as usize * self.width + x as usize..];
            for (to, from) in to.iter_mut().zip(from.chunks(self.width)) {
                to.copy_from_slice(&from[..W]);
            }
        } else {
            for (dy, to) in to.iter_mut().enumerate() {
                let row = &self.data[(y.saturating_add(dy as i32)).clamp(0, h - 1) as usize * self.width..][..self.width];
                for (dx, to) in to.iter_mut().enumerate() {
                    *to = row[x.saturating_add(dx as i32).clamp(0, w - 1) as usize];
                }
            }
        }
        to
    }

    /// `N` x `N` pixels at a place inside.
    #[inline]
    pub fn put<const N: usize>(&mut self, x: usize, y: usize, pixels: &[[u8; N]; N]) {
        for (to, from) in self.data[y * self.width + x..].chunks_mut(self.width).zip(pixels) {
            to[..N].copy_from_slice(from);
        }
    }

    /// The first `w` pixels of the first `h` rows.
    pub fn cut(&self, w: usize, h: usize) -> Vec<u8> {
        self.data.chunks(self.width).take(h).flat_map(|row| &row[..w]).copied().collect()
    }
}

/// Brightness and two colours.
pub type Planes = [Plane; 3];

/// Black, for `w` x `h` pixels, in whole blocks of 16.
pub fn black(w: usize, h: usize) -> Planes {
    let (w, h) = (w.next_multiple_of(16), h.next_multiple_of(16));
    [Plane::new(w, h, 16), Plane::new(w / 2, h / 2, 128), Plane::new(w / 2, h / 2, 128)]
}
