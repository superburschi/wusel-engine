// SPDX-License-Identifier: GPL-3.0-or-later
//
// Ported from FFmpeg 6.1.1, https://ffmpeg.org, libavcodec/vc1.c and vc1data.c:
// Copyright (c) 2011 Mashiat Sarker Shakkhar, Copyright (c) 2006-2007 Konstantin Shishkov.
// Published there under the GNU Lesser General Public License, version 2.1 or later, which allows
// the use under this project's licence.

//! What VC-1 says before a whole film, before a part of it and before each picture.

use super::super::bits::Bits;
use super::{Codes, err};
use crate::Result;

/// Said once, and at places from which the film can be played.
#[derive(Clone, Default)]
pub struct Whole {
    pub width: usize,
    pub height: usize,
    /// Shape of a pixel.
    pub pixel: (u32, u32),
    /// Two bits for repeated pictures in each header.
    repeats: bool,
    /// Buffers of a decoder nobody has, eight bits of each are skipped.
    buffers: u32,
    pub deblock: bool,
    far: bool,
    shapes: bool,
    pub overlap: bool,
    quantizer: u32,
    /// Both headers were read.
    pub known: bool,
}

const PIXEL: [(u32, u32); 14] = [
    (1, 1), (1, 1), (12, 11), (10, 11), (16, 11), (40, 33), (24, 11), (20, 11), (32, 11), (80, 33), (18, 11), (15, 11),
    (64, 33), (160, 99),
];

impl Whole {
    pub fn sequence(&mut self, b: &mut Bits) -> Result<()> {
        *self = Whole { pixel: (1, 1), ..Default::default() };
        if b.read(2) != 3 {
            return err("not the advanced profile");
        }
        b.skip(3);
        if b.read(2) != 1 {
            return err("colours that are not a quarter of the size");
        }
        b.skip(8);
        let polish = b.bit();
        (self.width, self.height) = ((b.read(12) as usize + 1) * 2, (b.read(12) as usize + 1) * 2);
        self.repeats = b.bit();
        let (halves, counted, between) = (b.bit(), b.bit(), b.bit());
        b.skip(1);
        if b.bit() || halves || counted || between || polish {
            return err("half pictures, counters or hints for polishing");
        }
        if self.width > 4096 || self.height > 4096 {
            return err("the size of the picture");
        }
        if b.bit() {
            b.skip(28);
            if b.bit() {
                self.pixel = match b.read(4) as usize {
                    15 => (b.read(8) + 1, b.read(8) + 1),
                    n => PIXEL.get(n).copied().unwrap_or((1, 1)),
                };
            }
            if b.bit() {
                let n = if b.bit() { 16 } else { 12 };
                b.skip(n);
            }
            if b.bit() {
                b.skip(24);
            }
        }
        if b.bit() {
            self.buffers = b.read(5);
            b.skip(8 + 32 * self.buffers as usize);
        }
        if b.left() < 0 { err("the header ends too early") } else { Ok(()) }
    }

    pub fn entry(&mut self, b: &mut Bits) -> Result<()> {
        if self.width == 0 {
            return err("an entry without a header");
        }
        b.skip(2);
        if b.bit() {
            return err("moving windows");
        }
        b.skip(1);
        self.deblock = b.bit();
        let coarse = b.bit();
        self.far = b.bit();
        let changing = b.read(2);
        if coarse || changing != 0 {
            return err("coarse colours or a changing quantizer");
        }
        self.shapes = b.bit();
        self.overlap = b.bit();
        self.quantizer = b.read(2);
        b.skip(8 * self.buffers as usize);
        if b.bit() && ((b.read(12) as usize + 1) * 2, (b.read(12) as usize + 1) * 2) != (self.width, self.height) {
            return err("another size within the film");
        }
        if self.far {
            b.skip(1);
        }
        if b.bit() || b.bit() {
            return err("scaled brightness");
        }
        if b.left() < 0 {
            return err("the header ends too early");
        }
        self.known = true;
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Stands for itself; `true`: between two others, nothing refers to it.
    Whole(bool),
    /// From the one before.
    After,
    /// From the ones before and after.
    Between,
    /// Nothing changes.
    Same,
}

/// One mark for each 16x16 pixels, in the header or beside the other data of each.
#[derive(Default)]
pub struct Marks {
    beside: bool,
    set: Vec<bool>,
}

impl Marks {
    #[inline]
    pub fn get(&self, at: usize, b: &mut Bits) -> bool {
        if self.beside { b.bit() } else { self.set[at] }
    }

    /// Also for later.
    pub fn keep(&mut self, at: usize, b: &mut Bits) -> bool {
        if self.beside {
            self.set[at] = b.bit();
        }
        self.set[at]
    }

    pub fn kept(&self, at: usize) -> bool {
        self.set[at]
    }

    fn none(&mut self, n: usize) {
        self.beside = false;
        self.set.clear();
        self.set.resize(n, false);
    }

    fn row(set: &mut [bool], b: &mut Bits) {
        if b.bit() {
            set.iter_mut().for_each(|s| *s = b.bit());
        }
    }

    fn column(&mut self, x: usize, w: usize, b: &mut Bits) {
        if b.bit() {
            self.set[x..].iter_mut().step_by(w).for_each(|s| *s = b.bit());
        }
    }

    fn read(&mut self, w: usize, h: usize, b: &mut Bits, codes: &Codes) -> Result<()> {
        self.none(w * h);
        let invert = b.bit();
        // 0: beside, 1 and 2: pairs, 3 and 4: sixes, 5: rows, 6: columns
        let how = codes.marks.get(b);
        match how {
            0 => {
                self.beside = true;
                return Ok(());
            }
            1 | 2 => {
                let odd = (w * h) & 1;
                if odd == 1 {
                    self.set[0] = b.bit();
                }
                for two in self.set[odd..].chunks_exact_mut(2) {
                    let v = codes.two.get(b);
                    (two[0], two[1]) = (v & 1 != 0, v & 2 != 0);
                }
            }
            3 | 4 => {
                let (sw, sh) = if h % 3 == 0 && w % 3 != 0 { (2, 3) } else { (3, 2) };
                for y in (h % sh..h).step_by(sh) {
                    for x in (w % sw..w).step_by(sw) {
                        let v = codes.six.get(b);
                        if v < 0 {
                            return err("marks");
                        }
                        for i in 0..6 {
                            self.set[(y + i / sw) * w + x + i % sw] = v >> i & 1 != 0;
                        }
                    }
                }
                for x in 0..w % sw {
                    self.column(x, w, b);
                }
                if h % sh != 0 {
                    Self::row(&mut self.set[w % sw..w], b);
                }
            }
            5 => self.set.chunks_mut(w).for_each(|row| Self::row(row, b)),
            6 => (0..w).for_each(|x| self.column(x, w, b)),
            _ => return err("the kind of marks"),
        }
        if how == 2 || how == 4 {
            // each one says whether something changes
            for i in 0..w * h {
                let (x, y) = (i % w, i / w);
                let from = match (x, y) {
                    (0, 0) => invert,
                    (_, 0) => self.set[i - 1],
                    (0, _) => self.set[i - w],
                    _ if self.set[i - 1] != self.set[i - w] => invert,
                    _ => self.set[i - 1],
                };
                self.set[i] ^= from;
            }
        } else if invert {
            self.set.iter_mut().for_each(|s| *s = !*s);
        }
        Ok(())
    }
}

/// 0, 10, 11.
pub fn one_two(b: &mut Bits) -> usize {
    if b.bit() { 1 + b.bit() as usize } else { 0 }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    /// Halves, mixed from the pixels beside.
    HalfSimple,
    Half,
    Quarter,
    /// Quarters, also for 8x8 pixels.
    Four,
}

/// Smoothed edges between the blocks of a whole picture.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Smooth {
    No,
    All,
    Marked,
}

pub struct Head {
    pub kind: Kind,
    /// Rounds the other way.
    pub down: bool,
    /// How much nearer the picture before is, of 256.
    pub part: i32,
    /// The quantizer, and its double with a half more.
    pub q: i32,
    pub scale: i32,
    /// Values keep a distance from 0 of this.
    pub gap: i32,
    pub smooth: Smooth,
    pub motion: Motion,
    /// Bits of the longest vectors.
    pub reach: [u32; 2],
    /// The shape of all blocks, or each has its own.
    pub shape: Option<u8>,
    pub shape_codes: usize,
    pub vectors: usize,
    pub coded: usize,
    pub bright: usize,
    pub colour: usize,
    pub dc: usize,
    /// The picture before was lighter or darker: factor and what is added.
    pub light: Option<(i32, i32)>,
    pub predicted: Marks,
    pub marked: Marks,
    pub four: Marks,
    pub direct: Marks,
    pub skipped: Marks,
}

const BETWEEN: [i32; 21] = [128, 85, 170, 64, 192, 51, 102, 153, 204, 43, 215, 37, 74, 111, 148, 185, 222, 32, 96, 160, 224];
const IMPLICIT: [i32; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 27, 29, 31,
];

/// Shapes of blocks: whole ones, two of 8x4 (the lower, the upper, both), two of 4x8 (the right,
/// the left, both), four.
pub const WHOLE: u8 = 0;
pub const LOWER: u8 = 1;
pub const UPPER: u8 = 2;
pub const FLAT: u8 = 3;
pub const RIGHT: u8 = 4;
pub const LEFT: u8 = 5;
pub const TALL: u8 = 6;
pub const FOUR: u8 = 7;

pub const MARKS_CODE: [(u32, u32); 7] = [(0, 4), (2, 2), (1, 3), (3, 2), (1, 4), (2, 3), (3, 3)];
pub const TWO_CODE: [(u32, u32); 4] = [(0, 1), (4, 3), (5, 3), (3, 2)];

impl Head {
    pub fn read(whole: &Whole, (w, h): (usize, usize), b: &mut Bits, codes: &Codes) -> Result<Head> {
        let mut kind = [Kind::After, Kind::Between, Kind::Whole(false), Kind::Whole(true), Kind::Same][b.unary(false, 4) as usize];
        if whole.repeats {
            b.skip(2);
        }
        let mut head = Head {
            kind,
            down: false,
            part: 0,
            q: 1,
            scale: 2,
            gap: 0,
            smooth: Smooth::No,
            motion: Motion::Quarter,
            reach: [9, 8],
            shape: Some(WHOLE),
            shape_codes: 0,
            vectors: 0,
            coded: 0,
            bright: 0,
            colour: 0,
            dc: 0,
            light: None,
            predicted: Marks::default(),
            marked: Marks::default(),
            four: Marks::default(),
            direct: Marks::default(),
            skipped: Marks::default(),
        };
        if kind == Kind::Same {
            return Ok(head);
        }
        head.down = b.bit();
        if kind == Kind::Between {
            let mut n = b.read(3) as usize;
            if n == 7 {
                n += b.read(4) as usize;
            }
            match BETWEEN.get(n) {
                Some(&part) => head.part = part,
                None if n == 22 => kind = Kind::Whole(true),
                None => return err("where a picture lies between others"),
            }
            head.kind = kind;
        }
        let index = b.read(5) as usize;
        if index == 0 {
            return err("the quantizer");
        }
        head.q = if whole.quantizer == 0 { IMPLICIT[index] } else { index as i32 };
        let q = head.q;
        head.scale = 2 * q + (index < 9 && b.bit()) as i32;
        let even = match whole.quantizer {
            0 => index < 9,
            1 => b.bit(),
            2 => false,
            _ => true,
        };
        head.gap = if even { 0 } else { q };
        match kind {
            Kind::Whole(_) => {
                head.predicted.read(w, h, b, codes)?;
                if whole.overlap {
                    head.smooth = if q >= 9 { Smooth::All } else { [Smooth::No, Smooth::All, Smooth::Marked][one_two(b)] };
                    if head.smooth == Smooth::Marked {
                        head.marked.read(w, h, b, codes)?;
                    }
                }
            }
            _ => {
                if whole.overlap && q >= 9 && kind == Kind::After {
                    head.smooth = Smooth::All;
                }
                let far = if whole.far { b.unary(false, 3) } else { 0 };
                head.reach = [far + 9 + (far >> 1), far + 8];
                if kind == Kind::After {
                    use Motion::*;
                    let low = q <= 12;
                    let mut n = b.unary(true, 4) as usize;
                    if n == 3 {
                        n = b.unary(true, 3) as usize;
                        let (scale, shift) = (b.read(6) as i32, b.read(6) as i32);
                        head.light = Some(if scale == 0 {
                            (-64, (255 - shift * 2) * 64 + if shift > 31 { 128 << 6 } else { 0 })
                        } else {
                            (scale + 32, if shift > 31 { shift - 64 } else { shift } * 64)
                        });
                    } else {
                        n = n.min(3);
                    }
                    head.motion = if low { [Quarter, Four, Half, HalfSimple] } else { [HalfSimple, Quarter, Half, Four] }[n];
                    if head.motion == Four { head.four.read(w, h, b, codes)? } else { head.four.none(w * h) }
                } else {
                    head.motion = if b.bit() { Motion::Quarter } else { Motion::HalfSimple };
                    head.direct.read(w, h, b, codes)?;
                }
                head.skipped.read(w, h, b, codes)?;
                head.vectors = b.read(2) as usize;
                head.coded = b.read(2) as usize;
                head.shape_codes = (q > 4) as usize + (q > 12) as usize;
                if whole.shapes {
                    head.shape = b.bit().then(|| [WHOLE, FLAT, TALL, FOUR][b.read(2) as usize]);
                }
            }
        }
        // (sets of codes: two for each kind of pictures, of whole blocks and of differences)
        let set = |n: usize| [if index <= 8 { 6 } else { 2 }, 0, 4][n];
        head.colour = set(one_two(b));
        head.bright = if matches!(kind, Kind::Whole(_)) { set(one_two(b)) } else { head.colour };
        head.dc = b.bit() as usize;
        if b.left() <= 0 { err("the header of a picture") } else { Ok(head) }
    }
}
