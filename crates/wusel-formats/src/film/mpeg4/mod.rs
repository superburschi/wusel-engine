// SPDX-License-Identifier: GPL-3.0-or-later
//
// Ported from FFmpeg 6.1.1, https://ffmpeg.org, libavcodec/mpeg4videodec.c, mpeg4video.h,
// ituh263dec.c, h263.c, h263data.c and simple_idct_template.c:
// Copyright (c) 2000, 2001 Fabrice Bellard, Copyright (c) 2001-2010 Michael Niedermayer,
// Copyright (c) 2001 Juan J. Sierralta P. Published there under the GNU Lesser General Public
// License, version 2.1 or later, which allows the use under this project's licence.

//! MPEG-4 part 2, simple profile: whole pictures and those that follow the one before. The films
//! of Settlers II and of the English and French Settlers III in the History Edition.

mod tables;

use super::bits::{Bits, Vlc};
use super::picture::{Plane, Planes, black};
use crate::{Error, Result};
use tables::*;

fn err<T>(m: &str) -> Result<T> {
    Err(Error::Invalid(format!("MPEG-4: {m}")))
}

const ZIGZAG: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42,
    49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];
/// Rows first: the values above are known.
const ACROSS: [u8; 64] = [
    0, 1, 2, 3, 8, 9, 16, 17, 10, 11, 4, 5, 6, 7, 15, 14, 13, 12, 19, 18, 24, 25, 32, 33, 26, 27, 20, 21, 22, 23, 28, 29, 30, 31,
    34, 35, 40, 41, 48, 49, 42, 43, 36, 37, 38, 39, 44, 45, 46, 47, 50, 51, 56, 57, 58, 59, 52, 53, 54, 55, 60, 61, 62, 63,
];
/// Columns first: those to the left are known.
const DOWN: [u8; 64] = [
    0, 8, 16, 24, 1, 9, 2, 10, 17, 25, 32, 40, 48, 56, 57, 49, 41, 33, 26, 18, 3, 11, 4, 12, 19, 27, 34, 42, 50, 58, 35, 43, 51,
    59, 20, 28, 5, 13, 6, 14, 21, 29, 36, 44, 52, 60, 37, 45, 53, 61, 22, 30, 7, 15, 23, 31, 38, 46, 54, 62, 39, 47, 55, 63,
];

/// The code for "zeros, then a value", with what its rarer forms need.
struct Runs {
    code: Vlc,
    run: &'static [u8; 102],
    level: &'static [u8; 102],
    /// The first number that means the last value of a block.
    last: usize,
    most_level: [[u8; 64]; 2],
    most_run: [[u8; 64]; 2],
}

/// The number for "something else follows".
const ESCAPE: usize = 102;

impl Runs {
    fn new(code: &[[u16; 2]; 103], run: &'static [u8; 102], level: &'static [u8; 102], last: usize) -> Runs {
        let (mut most_level, mut most_run) = ([[0; 64]; 2], [[0; 64]; 2]);
        for i in 0..ESCAPE {
            let (l, r, v) = ((i >= last) as usize, run[i], level[i]);
            let most: &mut u8 = &mut most_level[l][r as usize];
            *most = v.max(*most);
            let most: &mut u8 = &mut most_run[l][v as usize];
            *most = r.max(*most);
        }
        Runs { code: Vlc::numbered(code.iter().map(|c| (c[0], c[1]))), run, level, last, most_level, most_run }
    }

    /// Whether it is the last one, how many zeros, the value.
    #[inline]
    fn get(&self, b: &mut Bits) -> Result<(bool, usize, i32)> {
        let plain = |b: &mut Bits| match self.code.get(b) {
            i @ 0..102 => Ok((i as usize >= self.last, self.run[i as usize] as usize, self.level[i as usize] as i32)),
            i if i == ESCAPE as i32 => Err(true),
            _ => Err(false),
        };
        let sign = |b: &mut Bits, v: i32| if b.bit() { -v } else { v };
        let broken = |_| Error::Invalid("MPEG-4: a code of a block".into());
        match plain(b) {
            Ok((last, run, v)) => return Ok((last, run, sign(b, v))),
            Err(true) => {}
            Err(false) => return Err(broken(false)),
        }
        if !b.bit() {
            let (last, run, v) = plain(b).map_err(broken)?;
            let v = v + self.most_level[last as usize][run] as i32;
            return Ok((last, run, sign(b, v)));
        }
        if !b.bit() {
            let (last, run, v) = plain(b).map_err(broken)?;
            let run = run + self.most_run[last as usize][v as usize] as usize + 1;
            return Ok((last, run, sign(b, v)));
        }
        let (last, run) = (b.bit(), b.read(6) as usize);
        let first = b.bit();
        let v = b.signed(12);
        if !first || !b.bit() {
            return err("a mark is missing in a block");
        }
        Ok((last, run, v))
    }
}

struct Codes {
    kind_i: Vlc,
    kind_p: Vlc,
    coded: Vlc,
    motion: Vlc,
    dc: [Vlc; 2],
    intra: Runs,
    inter: Runs,
}

/// What the picture's header says of all its blocks.
struct Head {
    follows: bool,
    /// Halves are rounded down.
    down: bool,
    threshold: u8,
    /// Bits of the vectors.
    reach: u32,
}

/// What is known of the neighbours, with one column and one row more at the left and above.
struct Around {
    stride: usize,
    dc: Vec<i16>,
    /// The first column and the first row of a block.
    ac: Vec<[i16; 16]>,
}

impl Around {
    fn new(w: usize, h: usize) -> Around {
        Around { stride: w + 1, dc: vec![1024; (w + 1) * (h + 1)], ac: vec![[0; 16]; (w + 1) * (h + 1)] }
    }
}

pub struct Mpeg4 {
    pub width: usize,
    pub height: usize,
    /// Shape of a pixel.
    pub pixel: (u32, u32),
    codes: Box<Codes>,
    time_bits: u32,
    wide: usize,
    high: usize,
    now: Planes,
    before: Planes,
    around: [Around; 3],
    quant: Vec<u8>,
    /// Vectors of 8x8 pixels, half pixels; one row above, one column left and right.
    motion: Vec<[i16; 2]>,
    /// The first block of 16x16 of this part of the picture; what is before it must not be used.
    start: usize,
}

fn middle(a: i16, b: i16, c: i16) -> i32 {
    a.max(b).min(a.min(b).max(c)) as i32
}

impl Mpeg4 {
    /// `width`, `height`: as the container says it, until the film itself does.
    pub fn new(width: usize, height: usize) -> Mpeg4 {
        let of = |t: &[[u8; 2]]| Vlc::numbered(t.iter().map(|c| (c[0], c[1])));
        let codes = Codes {
            kind_i: Vlc::numbered(KIND_I_CODE.into_iter().zip(KIND_I_LEN)),
            kind_p: Vlc::numbered(KIND_P_CODE.into_iter().zip(KIND_P_LEN)),
            coded: of(&CODED),
            motion: of(&MOTION),
            dc: [of(&DC_BRIGHT), of(&DC_COLOUR)],
            intra: Runs::new(&INTRA, &INTRA_RUN, &INTRA_LEVEL, 67),
            inter: Runs::new(&INTER, &INTER_RUN, &INTER_LEVEL, 58),
        };
        let mut new = Mpeg4 {
            width: 0,
            height: 0,
            pixel: (1, 1),
            codes: Box::new(codes),
            time_bits: 0,
            wide: 0,
            high: 0,
            now: Planes::default(),
            before: Planes::default(),
            around: [Around::new(0, 0), Around::new(0, 0), Around::new(0, 0)],
            quant: Vec::new(),
            motion: Vec::new(),
            start: 0,
        };
        new.size(width, height);
        new
    }

    fn size(&mut self, width: usize, height: usize) {
        if (width, height) == (self.width, self.height) {
            return;
        }
        (self.width, self.height) = (width, height);
        (self.wide, self.high) = (width.div_ceil(16), height.div_ceil(16));
        (self.now, self.before) = (black(width, height), black(width, height));
        self.quant = vec![0; self.wide * self.high];
        self.motion = vec![[0; 2]; (2 * self.wide + 2) * (2 * self.high + 1)];
        self.around = [Around::new(2 * self.wide, 2 * self.high), Around::new(self.wide, self.high), Around::new(self.wide, self.high)];
    }

    /// The newest picture.
    pub fn planes(&self) -> &Planes {
        &self.now
    }

    /// One packet: headers and at most one picture. Without a new one the last stays.
    pub fn decode(&mut self, data: &[u8]) -> Result<()> {
        let mut at = 0;
        while let Some(i) = data[at..].windows(3).position(|w| w == [0, 0, 1]) {
            at += i + 3;
            let Some(&kind) = data.get(at) else { break };
            at += 1;
            match kind {
                0x20..=0x2f => self.layer(&mut Bits::new(&data[at..]))?,
                0xb6 => return self.picture(&mut Bits::new(&data[at..])),
                _ => {}
            }
        }
        Ok(())
    }

    fn layer(&mut self, b: &mut Bits) -> Result<()> {
        b.skip(9);
        let mut version = 1;
        if b.bit() {
            version = b.read(4);
            b.skip(3);
        }
        self.pixel = match b.read(4) {
            2 => (12, 11),
            3 => (10, 11),
            4 => (16, 11),
            5 => (40, 33),
            15 => (b.read(8).max(1), b.read(8).max(1)),
            _ => (1, 1),
        };
        if b.bit() {
            // (colours of a quarter of the size; no pictures from both sides)
            b.skip(3);
            if b.bit() {
                b.skip(79);
            }
        }
        if b.read(2) != 0 {
            return err("a picture that is no rectangle");
        }
        b.skip(1);
        let ticks = b.read(16);
        if ticks == 0 {
            return err("no time");
        }
        self.time_bits = (32 - (ticks - 1).leading_zeros()).max(1);
        b.skip(1);
        if b.bit() {
            b.skip(self.time_bits as usize);
        }
        b.skip(1);
        let width = b.read(13) as usize;
        b.skip(1);
        let height = b.read(13) as usize;
        b.skip(1);
        let (interlaced, _, sprites) = (b.bit(), b.bit(), b.read(if version == 1 { 1 } else { 2 }));
        if interlaced || sprites != 0 {
            return err("half pictures or sprites");
        }
        if b.bit() || b.bit() {
            return err("more than 8 bits or tables of its own");
        }
        if version != 1 && b.bit() {
            return err("quarters of pixels");
        }
        if !b.bit() {
            return err("a rating of its costs");
        }
        b.skip(1);
        if b.bit() || b.left() < 0 {
            return err("divided data");
        }
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return err("the size of the picture");
        }
        self.size(width, height);
        Ok(())
    }

    fn picture(&mut self, b: &mut Bits) -> Result<()> {
        if self.time_bits == 0 {
            return err("a picture without a header");
        }
        let kind = b.read(2);
        b.unary(false, 64);
        b.skip(1 + self.time_bits as usize + 1);
        if !b.bit() {
            // nothing new
            return Ok(());
        }
        if kind > 1 {
            return err("pictures from both sides or sprites");
        }
        let follows = kind == 1;
        let down = follows && b.bit();
        let threshold = DC_THRESHOLD[b.read(3) as usize];
        let mut quant = b.read(5) as i32;
        let reach = if follows { b.read(3) } else { 1 };
        if quant == 0 || reach == 0 {
            return err("the header of a picture");
        }
        let head = Head { follows, down, threshold, reach };
        std::mem::swap(&mut self.now, &mut self.before);
        self.forget(0);
        for y in 0..self.high {
            for x in 0..self.wide {
                let good = match self.part(b, &head, y * self.wide + x, &mut quant) {
                    _ if b.left() <= 0 => err("a picture ends too early"),
                    Ok(()) => self.block(b, &head, x, y, &mut quant),
                    e => e,
                };
                if good.is_err() {
                    // what is missing stays as it was
                    for (now, before) in self.now.iter_mut().zip(&self.before) {
                        let from = now.data.len() / self.high * y;
                        now.data[from..].copy_from_slice(&before.data[from..]);
                    }
                    return good;
                }
            }
        }
        Ok(())
    }

    /// Nothing is known of the neighbours any more.
    fn forget(&mut self, start: usize) {
        for a in &mut self.around {
            a.dc.fill(1024);
            a.ac.fill([0; 16]);
        }
        self.motion.fill([0; 2]);
        self.start = start;
    }

    /// Pictures may consist of parts that stand for themselves: whether one starts here.
    fn part(&mut self, b: &mut Bits, head: &Head, at: usize, quant: &mut i32) -> Result<()> {
        // up to the next whole byte a zero and ones, then many zeros and a one
        let fill = 8 - b.pos() as u32 % 8;
        if at == 0 || b.peek(fill) != (1 << (fill - 1)) - 1 {
            return Ok(());
        }
        let mut then = b.clone();
        then.skip(fill as usize);
        let zeros = if head.follows { 15 + head.reach } else { 16 };
        if then.read(zeros + 1) != 1 || then.left() <= 0 {
            return Ok(());
        }
        if then.read(usize::BITS - (self.wide * self.high - 1).leading_zeros()) as usize != at {
            return err("a part of a picture is missing");
        }
        let q = then.read(5) as i32;
        if q != 0 {
            *quant = q;
        }
        if then.bit() {
            // the picture's header once more
            then.unary(false, 64);
            then.skip(1 + self.time_bits as usize + 1 + 2 + 3 + if head.follows { 3 } else { 0 });
        }
        *b = then;
        self.forget(at);
        Ok(())
    }

    /// 16x16 pixels.
    fn block(&mut self, b: &mut Bits, head: &Head, x: usize, y: usize, quant: &mut i32) -> Result<()> {
        let kind = loop {
            if head.follows && b.bit() {
                self.quant[y * self.wide + x] = *quant as u8;
                self.follow(head, x, y, [[0; 2]; 4], false);
                return Ok(());
            }
            let kind = if head.follows { self.codes.kind_p.get(b) } else { self.codes.kind_i.get(b) };
            match (kind, head.follows) {
                (..0, _) => return err("the kind of a block"),
                (20, true) | (8, false) if b.left() > 0 => {}
                (_, true) => break kind as u32,
                // (numbered as in the others)
                (_, false) => break (kind as u32 & 3) | 4 | (kind as u32 & 4) << 1,
            }
        };
        let intra = kind & 4 != 0;
        let known = intra && b.bit();
        let coded = self.codes.coded.get(b);
        if coded < 0 {
            return err("which blocks there are");
        }
        let coded = (kind & 3) | (if intra { coded } else { coded ^ 15 } as u32) << 2;
        let own_dc = *quant < head.threshold as i32;
        if kind & 8 != 0 {
            *quant = (*quant + [-1, -2, 1, 2][b.read(2) as usize]).clamp(1, 31);
        }
        self.quant[y * self.wide + x] = *quant as u8;
        if intra {
            for n in 0..6 {
                self.whole(b, n, (x, y), coded & 32 >> n != 0, own_dc, known, *quant)?;
            }
            return Ok(());
        }
        let four = kind & 16 != 0;
        let mut vectors = [[0; 2]; 4];
        for n in 0..if four { 4 } else { 1 } {
            let guess = self.guess(x, y, n);
            for (v, guess) in vectors[n].iter_mut().zip(guess) {
                *v = self.vector(b, guess, head.reach)?;
            }
            if !four {
                vectors = [vectors[0]; 4];
            }
            let at = self.motion_at(x, y, n);
            self.motion[at] = vectors[n];
        }
        for (n, v) in vectors.into_iter().enumerate() {
            let at = self.motion_at(x, y, n);
            self.motion[at] = v;
        }
        self.follow(head, x, y, vectors, four);
        for n in 0..6 {
            if coded & 32 >> n == 0 {
                continue;
            }
            let mut c = [0i16; 64];
            let mut i = 0;
            loop {
                let (last, run, v) = self.codes.inter.get(b)?;
                i += run;
                let Some(&to) = ZIGZAG.get(i) else { return err("too much in a block") };
                let v = 2 * *quant * v + ((*quant - 1) | 1) * v.signum();
                c[to as usize] = v.clamp(-2048, 2047) as i16;
                i += 1;
                if last {
                    break;
                }
            }
            let (p, px, py) = place(n, x, y);
            transform::<true>(&mut c, &mut self.now[p], px, py);
        }
        Ok(())
    }

    fn motion_at(&self, x: usize, y: usize, n: usize) -> usize {
        (2 * y + n / 2 + 1) * (2 * self.wide + 2) + 2 * x + n % 2 + 1
    }

    /// The vector that is likely by its neighbours.
    fn guess(&self, x: usize, y: usize, n: usize) -> [i32; 2] {
        let at = self.motion_at(x, y, n);
        let up = at - (2 * self.wide + 2);
        let a = self.motion[at - 1];
        let here = y * self.wide + x;
        // (what is above belongs to another part, or there is nothing)
        if n < 2 && here < self.start + self.wide {
            if n == 0 && here + 1 == self.start + self.wide && x + 1 < self.wide {
                let c = self.motion[up + 2];
                return if x == 0 { c.map(|v| v as i32) } else { [middle(a[0], 0, c[0]), middle(a[1], 0, c[1])] };
            }
            return a.map(|v| v as i32);
        }
        let (b, c) = (self.motion[up], self.motion[[up + 2, up + 1, up + 1, up - 1][n]]);
        [middle(a[0], b[0], c[0]), middle(a[1], b[1], c[1])]
    }

    fn vector(&self, b: &mut Bits, guess: i32, reach: u32) -> Result<i16> {
        let v = self.codes.motion.get(b);
        if v < 0 {
            return err("a vector");
        }
        if v == 0 {
            return Ok(guess as i16);
        }
        let minus = b.bit();
        let v = ((v - 1) << (reach - 1)) + b.read(reach - 1) as i32 + 1;
        let v = guess + if minus { -v } else { v };
        // (it goes round)
        let free = 32 - 5 - reach;
        Ok((v << free >> free) as i16)
    }

    /// Pixels from the picture before.
    fn follow(&mut self, head: &Head, x: usize, y: usize, v: [[i16; 2]; 4], four: bool) {
        let (px, py) = (x as i32 * 16, y as i32 * 16);
        if !four {
            let [vx, vy] = v[0].map(|v| v as i32);
            shifted::<16, 17>(&self.before[0], &mut self.now[0], (px, py), (vx, vy), head.down);
            // (whatever is no whole pixel of the colours is a half)
            let half = |v: i32| v >> 1 | v & 1;
            for p in 1..3 {
                shifted::<8, 9>(&self.before[p], &mut self.now[p], (px / 2, py / 2), (half(vx), half(vy)), head.down);
            }
            return;
        }
        for (n, v) in v.into_iter().enumerate() {
            let at = (px + 8 * (n as i32 & 1), py + 8 * (n as i32 >> 1));
            shifted::<8, 9>(&self.before[0], &mut self.now[0], at, (v[0] as i32, v[1] as i32), head.down);
        }
        let of = |i: usize| {
            let sum: i32 = v.iter().map(|v| v[i] as i32).sum();
            [0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2][sum as usize & 15] + (sum >> 3)
        };
        for p in 1..3 {
            shifted::<8, 9>(&self.before[p], &mut self.now[p], (px / 2, py / 2), (of(0), of(1)), head.down);
        }
    }

    /// 8x8 pixels that stand for themselves.
    #[allow(clippy::too_many_arguments)]
    fn whole(&mut self, b: &mut Bits, n: usize, (x, y): (usize, usize), coded: bool, own_dc: bool, known: bool, quant: i32) -> Result<()> {
        let (p, px, py) = place(n, x, y);
        let scale = if p == 0 { DC_SCALE_BRIGHT } else { DC_SCALE_COLOUR }[quant as usize] as i32;
        let mut c = [0i16; 64];
        let mut i = 0;
        if own_dc {
            let bits = self.codes.dc[p.min(1)].get(b);
            if !(0..10).contains(&bits) {
                return err("a brightness");
            }
            if bits > 0 {
                let v = b.read(bits as u32) as i32;
                c[0] = if v >> (bits - 1) != 0 { v } else { v - (1 << bits) + 1 } as i16;
            }
            if bits > 8 {
                b.skip(1);
            }
            i = 1;
        }
        let a = &self.around[p];
        let at = (py / 8 + 1) * a.stride + px / 8 + 1;
        let (left, corner, up) = (a.dc[at - 1] as i32, a.dc[at - 1 - a.stride] as i32, a.dc[at - a.stride] as i32);
        let from_up = (left - corner).abs() < (corner - up).abs();
        if coded {
            let order = if !known { &ZIGZAG } else if from_up { &ACROSS } else { &DOWN };
            loop {
                let (last, run, v) = self.codes.intra.get(b)?;
                i += run;
                let Some(&to) = order.get(i) else { return err("too much in a block") };
                c[to as usize] = v as i16;
                i += 1;
                if last {
                    break;
                }
            }
        }
        let dc = c[0] as i32 + (if from_up { up } else { left } + scale / 2) / scale;
        if known {
            // the first row or column is the difference to the neighbour's
            let (from, step, shift, other) = if from_up {
                (at - a.stride, 1, 8, (y > 0 && n != 2 && n != 3).then(|| y * self.wide + x - self.wide))
            } else {
                (at - 1, 8, 0, (x > 0 && n != 1 && n != 3).then(|| y * self.wide + x - 1))
            };
            let theirs = other.map_or(quant, |o| self.quant[o] as i32);
            for i in 1..8 {
                let mut v = a.ac[from][i + shift] as i32;
                if theirs != quant {
                    let twice = v * theirs;
                    v = (twice + if twice >= 0 { quant >> 1 } else { -(quant >> 1) }) / quant;
                }
                c[i * step] = (c[i * step] as i32 + v) as i16;
            }
        }
        let a = &mut self.around[p];
        for i in 1..8 {
            a.ac[at][i] = c[i * 8];
            a.ac[at][i + 8] = c[i];
        }
        a.dc[at] = (dc * scale).clamp(0, 2047) as i16;
        for v in &mut c[1..] {
            if *v != 0 {
                let w = *v as i32;
                *v = (2 * quant * w + ((quant - 1) | 1) * w.signum()).clamp(-2048, 2047) as i16;
            }
        }
        c[0] = (dc * scale) as i16;
        transform::<false>(&mut c, &mut self.now[p], px, py);
        Ok(())
    }
}

/// Plane and place of the `n`th of the six blocks of 8x8.
fn place(n: usize, x: usize, y: usize) -> (usize, usize, usize) {
    if n < 4 { (0, 16 * x + 8 * (n & 1), 16 * y + 8 * (n >> 1)) } else { (n - 3, 8 * x, 8 * y) }
}

/// `N` x `N` pixels, moved by halves of pixels. (`M`: one more than `N`.)
#[inline]
fn shifted<const N: usize, const M: usize>(from: &Plane, to: &mut Plane, (x, y): (i32, i32), (vx, vy): (i32, i32), down: bool) {
    let p: [[u8; M]; M] = from.part(x + (vx >> 1), y + (vy >> 1));
    let mut out = [[0; N]; N];
    let less = down as u16;
    match (vx & 1 != 0, vy & 1 != 0) {
        (false, false) => out.iter_mut().zip(&p).for_each(|(o, p)| o.copy_from_slice(&p[..N])),
        (true, false) => {
            for (o, p) in out.iter_mut().zip(&p) {
                for i in 0..N {
                    o[i] = ((p[i] as u16 + p[i + 1] as u16 + 1 - less) >> 1) as u8;
                }
            }
        }
        (false, true) => {
            for (o, p) in out.iter_mut().zip(p.windows(2)) {
                for i in 0..N {
                    o[i] = ((p[0][i] as u16 + p[1][i] as u16 + 1 - less) >> 1) as u8;
                }
            }
        }
        (true, true) => {
            for (o, p) in out.iter_mut().zip(p.windows(2)) {
                for i in 0..N {
                    let sum = p[0][i] as u16 + p[0][i + 1] as u16 + p[1][i] as u16 + p[1][i + 1] as u16;
                    o[i] = ((sum + 2 - less) >> 2) as u8;
                }
            }
        }
    }
    to.put(x as usize, y as usize, &out);
}

/// From frequencies to pixels, or to what is added to them. (Exactly like this in FFmpeg, whose
/// encoder made these films: others drift away from it until the next whole picture.)
fn transform<const ADD: bool>(c: &mut [i16; 64], to: &mut Plane, x: usize, y: usize) {
    const W: [i32; 8] = [0, 22725, 21407, 19266, 16383, 12873, 8867, 4520];
    #[inline(always)]
    fn eight(v: [i32; 8], round: i32, shift: u32) -> [i32; 8] {
        let [w1, w2, w3, w4, w5, w6, w7] = [W[1], W[2], W[3], W[4], W[5], W[6], W[7]];
        let m = |w: i32, v: i32| w.wrapping_mul(v);
        let sum = |s: [i32; 4]| s[0].wrapping_add(s[1]).wrapping_add(s[2]).wrapping_add(s[3]);
        let (p, q) = (m(w4, v[0]).wrapping_add(round), m(w4, v[4]));
        let a = [
            sum([p, m(w2, v[2]), q, m(w6, v[6])]),
            sum([p, m(w6, v[2]), -q, m(-w2, v[6])]),
            sum([p, m(-w6, v[2]), -q, m(w2, v[6])]),
            sum([p, m(-w2, v[2]), q, m(-w6, v[6])]),
        ];
        let b = [
            sum([m(w1, v[1]), m(w3, v[3]), m(w5, v[5]), m(w7, v[7])]),
            sum([m(w3, v[1]), m(-w7, v[3]), m(-w1, v[5]), m(-w5, v[7])]),
            sum([m(w5, v[1]), m(-w1, v[3]), m(w7, v[5]), m(w3, v[7])]),
            sum([m(w7, v[1]), m(-w5, v[3]), m(w3, v[5]), m(-w1, v[7])]),
        ];
        std::array::from_fn(|i| {
            let (j, minus) = if i < 4 { (i, false) } else { (7 - i, true) };
            (if minus { a[j].wrapping_sub(b[j]) } else { a[j].wrapping_add(b[j]) }) >> shift
        })
    }
    for row in c.chunks_exact_mut(8) {
        if row[1..].iter().all(|&v| v == 0) {
            let v = row[0].wrapping_mul(8);
            row.fill(v);
            continue;
        }
        let v = eight(std::array::from_fn(|i| row[i] as i32), 1 << 10, 11);
        row.iter_mut().zip(v).for_each(|(to, v)| *to = v as i16);
    }
    let mut out = [[0i32; 8]; 8];
    for i in 0..8 {
        // (the rounding goes in before the multiplication there)
        let v = eight(std::array::from_fn(|j| c[8 * j + i] as i32), W[4] * ((1 << 19) / W[4]), 20);
        for (row, v) in out.iter_mut().zip(v) {
            row[i] = v;
        }
    }
    for (row, out) in to.data[y * to.width + x..].chunks_mut(to.width).zip(&out) {
        for (to, &v) in row.iter_mut().zip(out) {
            *to = (v + if ADD { *to as i32 } else { 0 }).clamp(0, 255) as u8;
        }
    }
}
