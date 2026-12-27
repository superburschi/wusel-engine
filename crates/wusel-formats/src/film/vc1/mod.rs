// SPDX-License-Identifier: GPL-3.0-or-later
//
// Ported from FFmpeg 6.1.1, https://ffmpeg.org, libavcodec/vc1dec.c, vc1_block.c, vc1_pred.c,
// vc1_mc.c and vc1_loopfilter.c:
// Copyright (c) 2011 Mashiat Sarker Shakkhar, Copyright (c) 2006-2007 Konstantin Shishkov.
// Published there under the GNU Lesser General Public License, version 2.1 or later, which allows
// the use under this project's licence.

//! VC-1, the pictures of Windows Media 9 (`WVC1`), as far as the films of Settlers I and III need
//! it: the advanced profile with whole pictures (no half ones), one quantizer for a picture.

mod head;
mod pixels;
mod tables;

use super::bits::{Bits, Vlc};
use super::picture::{Plane, Planes, black};
use crate::{Error, Result};
use head::*;
use pixels::*;
use tables::*;

fn err<T>(m: &str) -> Result<T> {
    Err(Error::Invalid(format!("VC-1: {m}")))
}

/// One of the eight codes for "zeros, then a value".
struct Runs {
    code: Vlc,
    value: &'static [[u8; 2]; 185],
    /// The first number that means the last value of a block, the number for "something else".
    last: i32,
    other: i32,
    most_value: [[u8; 64]; 2],
    most_run: [[u8; 64]; 2],
}

const LAST: [i32; 8] = [119, 99, 85, 81, 67, 58, 126, 109];
const OTHER: [i32; 8] = [185, 168, 132, 148, 102, 102, 162, 174];

impl Runs {
    fn new(n: usize) -> Runs {
        let (last, other) = (LAST[n], OTHER[n]);
        let (mut most_value, mut most_run) = ([[0; 64]; 2], [[0; 64]; 2]);
        for (i, &[run, v]) in VALUE[n][..other as usize].iter().enumerate() {
            let l = (i as i32 >= last) as usize;
            let most: &mut u8 = &mut most_value[l][run as usize];
            *most = v.max(*most);
            let most: &mut u8 = &mut most_run[l][v as usize];
            *most = run.max(*most);
        }
        let code = Vlc::numbered(VALUES[n][..=other as usize].iter().map(|c| (c[0], c[1])));
        Runs { code, value: &VALUE[n], last, other, most_value, most_run }
    }
}

struct Codes {
    marks: Vlc,
    two: Vlc,
    six: Vlc,
    coded_i: Vlc,
    coded_p: [Vlc; 4],
    vectors: [Vlc; 4],
    shape: [Vlc; 3],
    one_shape: [Vlc; 3],
    quarters: [Vlc; 3],
    /// Brightness and colours, two of each.
    dc: [[Vlc; 2]; 2],
    runs: [Runs; 8],
}

impl Codes {
    fn new() -> Codes {
        fn sets<const S: usize, const N: usize>(code: &[[u32; N]; S], len: &[[u32; N]; S]) -> [Vlc; S] {
            std::array::from_fn(|i| Vlc::numbered(code[i].iter().copied().zip(len[i].iter().copied())))
        }
        let pairs = |t: &[[u32; 2]]| Vlc::numbered(t.iter().map(|c| (c[0], c[1])));
        Codes {
            marks: Vlc::numbered(MARKS_CODE),
            two: Vlc::numbered(TWO_CODE),
            six: Vlc::numbered(SIX_CODE.into_iter().zip(SIX_LEN)),
            coded_i: pairs(&CODED_I),
            coded_p: sets(&CODED_P_CODE, &CODED_P_LEN),
            vectors: sets(&MOTION_CODE, &MOTION_LEN),
            shape: sets(&SHAPE_CODE, &SHAPE_LEN),
            one_shape: sets(&ONE_SHAPE_CODE, &ONE_SHAPE_LEN),
            quarters: sets(&QUARTERS_CODE, &QUARTERS_LEN),
            dc: [[pairs(&DC_BRIGHT_0), pairs(&DC_BRIGHT_1)], [pairs(&DC_COLOUR_0), pairs(&DC_COLOUR_1)]],
            runs: std::array::from_fn(Runs::new),
        }
    }
}

type Vector = [i16; 2];

/// A picture to which others refer.
#[derive(Default)]
struct Frame {
    planes: Planes,
    /// For each 16x16 pixels the vector from which those of the pictures before it are made.
    motion: Vec<Vector>,
    time: f64,
    /// There is a picture in it.
    there: bool,
}

/// What is known of the 8x8 pixels around, with one column and one row more at the left and above.
#[derive(Default)]
struct Around {
    stride: usize,
    dc: Vec<i16>,
    /// The first column and the first row of a block.
    ac: Vec<[i16; 16]>,
    /// It stands for itself.
    whole: Vec<bool>,
    /// Which quarters have values (upper left 8, upper right 4, lower left 2, lower right 1).
    set: Vec<u8>,
    shape: Vec<u8>,
}

impl Around {
    fn new(w: usize, h: usize) -> Around {
        let n = (w + 1) * (h + 1);
        Around { stride: w + 1, dc: vec![0; n], ac: vec![[0; 16]; n], whole: vec![false; n], set: vec![0; n], shape: vec![0; n] }
    }
}

/// How long the numbers of the longest form are, once a picture has said it.
type Long = Option<(u32, u32)>;

pub struct Vc1 {
    pub whole: Whole,
    codes: Box<Codes>,
    /// In blocks of 16x16.
    wide: usize,
    high: usize,
    /// The one being decoded, the one before, the one after (in time).
    now: Frame,
    before: Frame,
    after: Frame,
    around: [Around; 3],
    /// Vectors of 8x8 pixels, those of 4x4 of the colours; for pictures between others the one
    /// to the picture before and after of each 16x16.
    motion: Vec<Vector>,
    motion_colour: Vec<Vector>,
    motion_two: [Vec<Vector>; 2],
    /// Whether the brightness of a block has values, for the next one.
    coded: Vec<bool>,
    /// Values that wait for smoothing.
    waiting: [Vec<i16>; 3],
    clean: Vec<u8>,
    c: [i16; 64],
    long: Long,
}

/// The four orders of the values of 8x8 pixels: for differences, plain, columns first, rows first.
const ORDERS: [[u8; 64]; 4] = {
    let mut to = ORDER;
    let mut i = 0;
    while i < 256 {
        let v = ORDER[i / 64][i % 64];
        to[i / 64][i % 64] = v >> 3 | (v & 7) << 3;
        i += 1;
    }
    to
};

/// The shapes of a block of its own by their numbers.
const ONE_SHAPE: [[u8; 8]; 3] = [
    [FLAT, TALL, WHOLE, FOUR, UPPER, LOWER, RIGHT, LEFT],
    [WHOLE, RIGHT, LEFT, FOUR, FLAT, TALL, LOWER, UPPER],
    [WHOLE, TALL, FOUR, LOWER, RIGHT, LEFT, FLAT, UPPER],
];

/// Takes out what keeps the data from looking like the beginning of something.
fn unescape(data: &[u8], to: &mut Vec<u8>) {
    to.clear();
    let mut i = 0;
    while i < data.len() {
        if data[i] == 3 && i >= 2 && data[i - 1] == 0 && data[i - 2] == 0 && data.get(i + 1).is_some_and(|&v| v < 4) {
            i += 1;
        }
        to.push(data[i]);
        i += 1;
    }
}

/// Whether it is the last one, how many zeros, the value.
#[inline]
fn value(runs: &Runs, b: &mut Bits, q: i32, long: &mut Long) -> Result<(bool, usize, i32)> {
    let sign = |b: &mut Bits, v: i32| if b.bit() { -v } else { v };
    let plain = |b: &mut Bits| {
        let i = runs.code.get(b);
        (i, if i < 0 || i >= runs.other { [0; 2] } else { runs.value[i as usize] })
    };
    let (i, [run, v]) = plain(b);
    if i < 0 {
        return err("a code of a block");
    }
    if i != runs.other {
        return Ok((i >= runs.last || b.left() < 0, run as usize, sign(b, v as i32)));
    }
    let how = if b.bit() { 0 } else { 2 - b.bit() as u32 };
    if how < 2 {
        let (i, [run, v]) = plain(b);
        if i < 0 || i == runs.other {
            return err("a code of a block");
        }
        let (last, mut run, mut v) = (i >= runs.last, run as usize, v as usize);
        if how == 0 {
            v += runs.most_value[last as usize][run] as usize;
        } else {
            run += runs.most_run[last as usize][v] as usize + 1;
        }
        return Ok((last, run, sign(b, v as i32)));
    }
    let last = b.bit();
    let (value_bits, run_bits) = *long.get_or_insert_with(|| {
        let bits = if q >= 8 {
            b.unary(true, 6) + 2
        } else {
            match b.read(3) {
                0 => b.read(2) + 8,
                n => n,
            }
        };
        (bits, 3 + b.read(2))
    });
    let run = b.read(run_bits) as usize;
    let minus = b.bit();
    let v = b.read(value_bits) as i32;
    Ok((last, run, if minus { -v } else { v }))
}

enum From {
    Before,
    After,
}

fn middle(a: i16, b: i16, c: i16) -> i32 {
    a.max(b).min(a.min(b).max(c)) as i32
}

fn middle_of_four(v: [i32; 4]) -> i32 {
    // (without the smallest and the largest one)
    (v.iter().sum::<i32>() - v.iter().min().unwrap() - v.iter().max().unwrap()) / 2
}

fn colour_vector(v: Vector) -> Vector {
    v.map(|v| (v + (v & 3 == 3) as i16) >> 1)
}

/// Plane and place in it of the `n`th of the six blocks of 8x8, in blocks.
fn place(n: usize, x: usize, y: usize) -> (usize, usize, usize) {
    if n < 4 { (0, 2 * x + (n & 1), 2 * y + (n >> 1)) } else { (n - 3, x, y) }
}

const DIFFERENCE: [i32; 6] = [0, 1, 3, 7, 15, 31];
const DIFFERENCE_BITS: [u32; 6] = [0, 2, 3, 4, 5, 8];

impl Vc1 {
    /// `extra`: what the container says besides.
    pub fn new(extra: &[u8]) -> Result<Vc1> {
        let mut new = Vc1 {
            whole: Whole::default(),
            codes: Box::new(Codes::new()),
            wide: 0,
            high: 0,
            now: Frame::default(),
            before: Frame::default(),
            after: Frame::default(),
            around: Default::default(),
            motion: Vec::new(),
            motion_colour: Vec::new(),
            motion_two: Default::default(),
            coded: Vec::new(),
            waiting: Default::default(),
            clean: Vec::new(),
            c: [0; 64],
            long: None,
        };
        let start = extra.windows(3).position(|w| w == [0, 0, 1]).unwrap_or(extra.len());
        new.headers(&extra[start..])?;
        if !new.whole.known {
            return err("no header");
        }
        let (w, h) = (new.whole.width, new.whole.height);
        let (wide, high) = (w.div_ceil(16), h.div_ceil(16));
        (new.wide, new.high) = (wide, high);
        for f in [&mut new.now, &mut new.before, &mut new.after] {
            f.planes = black(w, h);
            f.motion = vec![[0; 2]; wide * high];
        }
        new.around = [Around::new(2 * wide, 2 * high), Around::new(wide, high), Around::new(wide, high)];
        new.motion = vec![[0; 2]; 4 * wide * high];
        new.motion_colour = vec![[0; 2]; wide * high];
        new.motion_two = [vec![[0; 2]; wide * high], vec![[0; 2]; wide * high]];
        new.coded = vec![false; (2 * wide + 1) * (2 * high + 1)];
        if new.whole.overlap {
            new.waiting = [vec![0; 256 * wide * high], vec![0; 64 * wide * high], vec![0; 64 * wide * high]];
        }
        Ok(new)
    }

    /// Parts that begin with 0, 0, 1 and their kind; the place of a picture among them.
    fn headers(&mut self, data: &[u8]) -> Result<Option<std::ops::Range<usize>>> {
        let next = |from: usize| data[from..].windows(3).position(|w| w == [0, 0, 1]).map_or(data.len(), |i| from + i);
        let (mut at, mut picture) = (0, None);
        while at + 4 <= data.len() {
            let to = next(at + 4);
            match data[at + 3] {
                0x0d => picture = Some(at + 4..to),
                kind @ (0x0e | 0x0f) => {
                    let mut clean = Vec::new();
                    unescape(&data[at + 4..to], &mut clean);
                    let mut b = Bits::new(&clean);
                    if kind == 0x0e {
                        let mut whole = self.whole.clone();
                        whole.entry(&mut b)?;
                        self.whole = whole;
                    } else if !self.whole.known {
                        self.whole.sequence(&mut b)?;
                    }
                }
                0x0b | 0x0c => return err("a picture in parts"),
                _ => {}
            }
            at = to;
        }
        Ok(picture)
    }

    /// One packet. `show` gets the picture that is to be shown next, if there is one: they come in
    /// another order than they are shown. What is broken in one stays as it was before.
    pub fn decode(&mut self, data: &[u8], time: f64, show: &mut dyn FnMut(f64, &Planes)) -> Result<()> {
        let data = if data.starts_with(&[0, 0, 1]) {
            let Some(r) = self.headers(data)? else { return Ok(()) };
            &data[r]
        } else {
            data
        };
        let mut clean = std::mem::take(&mut self.clean);
        unescape(data, &mut clean);
        let good = self.picture(&mut Bits::new(&clean), time, show);
        self.clean = clean;
        good
    }

    /// What is left after the last packet.
    pub fn last(&mut self, show: &mut dyn FnMut(f64, &Planes)) {
        if std::mem::take(&mut self.after.there) {
            show(self.after.time, &self.after.planes);
        }
    }

    fn picture(&mut self, b: &mut Bits, time: f64, show: &mut dyn FnMut(f64, &Planes)) -> Result<()> {
        let mut head = Head::read(&self.whole, (self.wide, self.high), b, &self.codes)?;
        let between = matches!(head.kind, Kind::Between | Kind::Whole(true));
        if between {
            if !self.before.there || !self.after.there {
                return Ok(());
            }
        } else {
            if self.after.there {
                show(self.after.time, &self.after.planes);
            } else if !matches!(head.kind, Kind::Whole(_)) {
                return err("a picture without the one before");
            }
            std::mem::swap(&mut self.before, &mut self.after);
            if let Some((scale, add)) = head.light {
                // (it was shown as it was; all that refers to it from now on finds other light)
                let bright: [u8; 256] = std::array::from_fn(|i| ((scale * i as i32 + add + 32) >> 6).clamp(0, 255) as u8);
                let colour: [u8; 256] = std::array::from_fn(|i| ((scale * (i as i32 - 128) + 128 * 64 + 32) >> 6).clamp(0, 255) as u8);
                for (p, table) in self.before.planes.iter_mut().zip([&bright, &colour, &colour]) {
                    p.data.iter_mut().for_each(|v| *v = table[*v as usize]);
                }
            }
        }
        (self.now.time, self.now.there) = (time, true);
        self.now.motion.fill([0; 2]);
        if head.kind == Kind::Same {
            for (now, before) in self.now.planes.iter_mut().zip(&self.before.planes) {
                now.data.copy_from_slice(&before.data);
            }
        } else {
            if let Err(e) = self.blocks(b, &mut head) {
                log::debug!("{e}");
            }
            if head.smooth != Smooth::No {
                self.smooth(&head);
            }
            if self.whole.deblock {
                if head.kind == Kind::After { self.deblock_some(head.q) } else { self.deblock_all(head.q) }
            }
        }
        if between {
            show(self.now.time, &self.now.planes);
        } else {
            std::mem::swap(&mut self.now, &mut self.after);
        }
        Ok(())
    }

    fn blocks(&mut self, b: &mut Bits, head: &mut Head) -> Result<()> {
        self.long = None;
        for y in 0..self.high {
            for x in 0..self.wide {
                let good = match head.kind {
                    Kind::Whole(_) if b.left() <= 1 => err("a picture ends too early"),
                    Kind::Whole(_) => self.block_whole(b, head, x, y),
                    Kind::Between => self.block_between(b, head, x, y),
                    _ => self.block_after(b, head, x, y),
                };
                if good.is_err() || b.left() < 0 {
                    // what is missing stays as it was
                    for (now, before) in self.now.planes.iter_mut().zip(&self.before.planes) {
                        let from = now.data.len() / self.high * y;
                        now.data[from..].copy_from_slice(&before.data[from..]);
                    }
                    for a in &mut self.around {
                        let from = (a.whole.len() / a.stride - 1) / self.high * y + 1;
                        a.whole[from * a.stride..].fill(false);
                        a.set[from * a.stride..].fill(0);
                    }
                    return good.and(err("a picture ends too early"));
                }
            }
        }
        Ok(())
    }

    fn block_whole(&mut self, b: &mut Bits, head: &mut Head, x: usize, y: usize) -> Result<()> {
        let mb = y * self.wide + x;
        let coded = self.codes.coded_i.get(b);
        if coded < 0 {
            return err("which blocks there are");
        }
        let known = head.predicted.get(mb, b);
        if head.smooth == Smooth::Marked {
            head.marked.keep(mb, b);
        }
        let stride = 2 * self.wide + 1;
        for n in 0..6 {
            let mut coded = coded & 32 >> n != 0;
            if n < 4 {
                // whether it is as with its neighbours
                let at = (2 * y + n / 2 + 1) * stride + 2 * x + n % 2 + 1;
                let (left, corner, up) = (self.coded[at - 1], self.coded[at - 1 - stride], self.coded[at - stride]);
                coded ^= if corner == up { left } else { up };
                self.coded[at] = coded;
            }
            self.stand_alone(b, head, n, (x, y), coded, known)?;
        }
        Ok(())
    }

    /// A difference of vectors, whether the 16x16 or 8x8 pixels stand for themselves and whether
    /// something else follows.
    fn vector(&self, b: &mut Bits, head: &Head) -> Result<([i32; 2], bool, bool)> {
        let n = self.codes.vectors[head.vectors].get(b) + 1;
        if n <= 0 {
            return err("a vector");
        }
        let (n, more) = if n > 36 { (n - 37, true) } else { (n, false) };
        let quarter = matches!(head.motion, Motion::Quarter | Motion::Four);
        Ok(match n {
            35 => (head.reach.map(|r| b.read(r - 1 + quarter as u32) as i32), false, more),
            36 => ([0; 2], true, more),
            _ => {
                let d = [n % 6, n / 6].map(|n| {
                    let n = n as usize;
                    let bits = DIFFERENCE_BITS[n] - (n == 5 && !quarter) as u32;
                    if n == 0 {
                        return 0;
                    }
                    let v = b.read(bits) as i32;
                    let d = (v >> 1) + DIFFERENCE[n];
                    if v & 1 != 0 { -d } else { d }
                });
                (d, false, more)
            }
        })
    }

    /// The vector of 16x16 pixels (`one`) or of the `n`th 8x8 by those of its neighbours.
    fn guess(&mut self, b: &mut Bits, head: &Head, (x, y): (usize, usize), n: usize, d: [i32; 2], one: bool) {
        let stride = 2 * self.wide;
        let at = (2 * y + n / 2) * stride + 2 * x + n % 2;
        let (up_ok, left_ok) = (y > 0 || n > 1, x > 0 || n & 1 == 1);
        let end = x + 1 == self.wide;
        let mut a = [0; 2];
        let mut corner = [0; 2];
        let mut c = [0; 2];
        if up_ok {
            a = self.motion[at - stride];
            let to = match n {
                _ if one => at + 2 - if end { 3 } else { 0 },
                0 => if x > 0 { at - 1 } else { at + 1 },
                1 => if end { at - 1 } else { at + 1 },
                2 => at + 1,
                _ => at - 1,
            };
            if !one || self.wide > 1 {
                corner = self.motion[to - stride];
            }
        }
        if left_ok {
            c = self.motion[at - 1];
        }
        let corner_ok = up_ok && (!one || self.wide > 1);
        let mut p = match up_ok as u8 + corner_ok as u8 + left_ok as u8 {
            2.. => [middle(a[0], corner[0], c[0]), middle(a[1], corner[1], c[1])],
            _ => (if up_ok { a } else { c }).map(|v| v as i32),
        };
        // not too far outside
        let least = if one { -60 } else { -28 };
        for (p, (here, size)) in p.iter_mut().zip([(x * 64 + (n & 1) * 32, self.wide), (y * 64 + (n >> 1) * 32, self.high)]) {
            *p = (*p).clamp(least - here as i32, size as i32 * 64 - 4 - here as i32);
        }
        if up_ok && left_ok {
            // if it is far from one of them, one bit says which it is
            let a_map = &self.around[0];
            let i = (2 * y + n / 2 + 1) * a_map.stride + 2 * x + n % 2 + 1;
            let far = |to: Vector, whole: bool| {
                let to = if whole { [0; 2] } else { to };
                (p[0] - to[0] as i32).abs() + (p[1] - to[1] as i32).abs() > 32
            };
            if far(a, a_map.whole[i - a_map.stride]) || far(c, a_map.whole[i - 1]) {
                p = (if b.bit() { a } else { c }).map(|v| v as i32);
            }
        }
        let v = self.around_range(head, p, d);
        self.motion[at] = v;
        if one {
            self.motion[at + 1] = v;
            self.motion[at + stride] = v;
            self.motion[at + stride + 1] = v;
        }
    }

    /// The sum; it goes round at the ends of what can be said.
    fn around_range(&self, head: &Head, p: [i32; 2], d: [i32; 2]) -> Vector {
        let twice = if matches!(head.motion, Motion::Quarter | Motion::Four) { 1 } else { 2 };
        std::array::from_fn(|i| {
            let r = 1 << (head.reach[i] - 1);
            (((p[i] + d[i] * twice + r) & (2 * r - 1)) - r) as i16
        })
    }

    /// 16x16 pixels from another picture, `mix`: halfway to what is there.
    fn follow(&mut self, head: &Head, (x, y): (usize, usize), v: Vector, from: From, mixed: bool) {
        let from = match from {
            From::Before => &self.before.planes,
            From::After => &self.after.planes,
        };
        let (w, h) = (self.whole.width, self.whole.height);
        let [vx, vy] = v.map(|v| v as i32);
        let sx = (16 * x as i32 + (vx >> 2)).clamp(-17, w as i32);
        let sy = (16 * y as i32 + (vy >> 2)).clamp(-18, h as i32 + 1);
        let p: [[u8; 16]; 16] = if head.motion == Motion::HalfSimple {
            halves::<16, 17>(&from[0].part_of(w, h, sx, sy), vx & 2 != 0, vy & 2 != 0, head.down)
        } else {
            quarters::<16, 19>(&from[0].part_of(w, h, sx - 1, sy - 1), (vx & 3) as usize, (vy & 3) as usize, head.down)
        };
        let to = &mut self.now.planes;
        if mixed { mix(&mut to[0], 16 * x, 16 * y, &p) } else { to[0].put(16 * x, 16 * y, &p) }
        let v = colour_vector(v);
        for i in 1..3 {
            let p = colour_part(&from[i], (w / 2, h / 2), (x, y), v, head.down);
            if mixed { mix(&mut to[i], 8 * x, 8 * y, &p) } else { to[i].put(8 * x, 8 * y, &p) }
        }
    }

    fn follow_quarter(&mut self, head: &Head, (x, y): (usize, usize), n: usize, v: Vector) {
        let (w, h) = (self.whole.width, self.whole.height);
        let [vx, vy] = v.map(|v| v as i32);
        let (tx, ty) = (16 * x + 8 * (n & 1), 16 * y + 8 * (n >> 1));
        let sx = (tx as i32 + (vx >> 2)).clamp(-17, w as i32);
        let sy = (ty as i32 + (vy >> 2)).clamp(-18, h as i32 + 1);
        let p = self.before.planes[0].part_of(w, h, sx - 1, sy - 1);
        self.now.planes[0].put(tx, ty, &quarters::<8, 11>(&p, (vx & 3) as usize, (vy & 3) as usize, head.down));
    }

    fn block_after(&mut self, b: &mut Bits, head: &Head, x: usize, y: usize) -> Result<()> {
        let mb = y * self.wide + x;
        let four = head.four.get(mb, b);
        let skipped = head.skipped.get(mb, b);
        let coded_code = &self.codes.coded_p[head.coded];
        let mut alone = [false; 6];
        let mut coded = [false; 6];
        let mut known = false;
        self.motion_colour[mb] = [0; 2];
        if !four {
            let (d, whole, more) = if skipped { ([0; 2], false, false) } else { self.vector(b, head)? };
            alone = [whole; 6];
            if whole {
                let at = 4 * y * self.wide + 2 * x;
                for at in [at, at + 2 * self.wide] {
                    self.motion[at..at + 2].fill([0; 2]);
                }
            } else {
                self.guess(b, head, (x, y), 0, d, true);
            }
            if whole {
                known = b.bit();
            }
            if more {
                let c = self.codes.coded_p[head.coded].get(b);
                if c < 0 {
                    return err("which blocks there are");
                }
                coded = std::array::from_fn(|n| c & 32 >> n != 0);
            }
            if !whole {
                let v = self.motion[4 * y * self.wide + 2 * x];
                self.now.motion[mb] = v;
                self.motion_colour[mb] = colour_vector(v);
                self.follow(head, (x, y), v, From::Before, false);
            }
            // (a shape is said if anything follows at all, even if it is nothing)
            return self.six(b, head, (x, y), alone, coded, known, more && !whole);
        }
        let mut c = 0;
        if !skipped {
            c = coded_code.get(b);
            if c < 0 {
                return err("which blocks there are");
            }
        }
        let mut v = [[0; 2]; 4];
        for n in 0..4 {
            let mut d = [0; 2];
            if c & 32 >> n != 0 {
                (d, alone[n], coded[n]) = self.vector(b, head)?;
            }
            let at = (2 * y + n / 2) * 2 * self.wide + 2 * x + n % 2;
            if alone[n] {
                self.motion[at] = [0; 2];
            } else {
                self.guess(b, head, (x, y), n, d, false);
                v[n] = self.motion[at];
                self.follow_quarter(head, (x, y), n, v[n]);
            }
            let a = &mut self.around[0];
            a.whole[(2 * y + n / 2 + 1) * a.stride + 2 * x + n % 2 + 1] = alone[n];
        }
        // the colours: something in the middle
        let there: Vec4 = Vec4::of(&v, &alone);
        if let Some(v) = there.middle() {
            self.now.motion[mb] = v;
            let v = colour_vector(v);
            self.motion_colour[mb] = v;
            for i in 1..3 {
                let size = (self.whole.width / 2, self.whole.height / 2);
                let p = colour_part(&self.before.planes[i], size, (x, y), v, head.down);
                self.now.planes[i].put(8 * x, 8 * y, &p);
            }
        }
        for n in 4..6 {
            alone[n] = there.n <= 1;
            coded[n] = c & 32 >> n != 0;
        }
        let some = (0..6).any(|n| coded[n] && !alone[n]);
        if alone[..4].contains(&true) || some {
            let beside = |n: usize| {
                let (p, bx, by) = place(n, x, y);
                let a = &self.around[p];
                let at = (by + 1) * a.stride + bx + 1;
                // (within these 16x16 the flags are there already)
                (by > 0 && a.whole[at - a.stride]) || (bx > 0 && a.whole[at - 1])
            };
            if (0..6).any(|n| alone[n] && beside(n)) {
                known = b.bit();
            }
        }
        self.six(b, head, (x, y), alone, coded, known, some)
    }

    /// The six blocks of 8x8 of 16x16 pixels; `shape`: their shape is said before them, if not all
    /// of the picture have the same.
    #[allow(clippy::too_many_arguments)]
    fn six(&mut self, b: &mut Bits, head: &Head, at: (usize, usize), alone: [bool; 6], coded: [bool; 6], known: bool, shape: bool) -> Result<()> {
        // -1: each block has its own; 8: it is for all of them
        let mut how = head.shape.unwrap_or(0) as i32;
        if shape && head.shape.is_none() {
            how = self.codes.shape[head.shape_codes].get(b);
            if how < 0 {
                return err("the shape of the blocks");
            }
        }
        let mut first = true;
        for n in 0..6 {
            if alone[n] {
                self.stand_alone(b, head, n, at, coded[n], known)?;
                continue;
            }
            let (p, bx, by) = place(n, at.0, at.1);
            let (mut set, mut one) = (0, WHOLE);
            if coded[n] {
                (set, one) = self.difference(b, head, (p, bx, by), how, first)?;
                if head.shape.is_none() && how < 8 {
                    how = -1;
                }
                first = false;
            }
            let a = &mut self.around[p];
            let i = (by + 1) * a.stride + bx + 1;
            (a.whole[i], a.dc[i], a.set[i], a.shape[i]) = (false, 0, set, one);
        }
        Ok(())
    }

    fn block_between(&mut self, b: &mut Bits, head: &Head, x: usize, y: usize) -> Result<()> {
        let mb = y * self.wide + x;
        let direct = head.direct.get(mb, b);
        let skipped = head.skipped.get(mb, b);
        let mut d = [[0; 2]; 2];
        let (mut alone, mut more) = (false, false);
        // from the one before, from the one after
        let mut ways = [true, true];
        if !direct {
            if !skipped {
                (d[0], alone, more) = self.vector(b, head)?;
                d[1] = d[0];
            }
            if !alone {
                let nearer_after = head.part >= 128;
                ways = match one_two(b) {
                    0 => [!nearer_after, nearer_after],
                    1 => [nearer_after, !nearer_after],
                    _ => {
                        d[0] = [0; 2];
                        [true, true]
                    }
                };
                if more && ways == [true, true] {
                    (d[0], alone, more) = self.vector(b, head)?;
                }
            }
        }
        let read_coded = |b: &mut Bits, codes: &Codes| match codes.coded_p[head.coded].get(b) {
            ..0 => err("which blocks there are"),
            c => Ok(std::array::from_fn(|n| c & 32 >> n != 0)),
        };
        let v = self.guess_two(head, (x, y), d, direct, alone, ways);
        if !alone {
            match ways {
                [true, true] => {
                    self.follow(head, (x, y), v[0], From::Before, false);
                    self.follow(head, (x, y), v[1], From::After, true);
                }
                [true, _] => self.follow(head, (x, y), v[0], From::Before, false),
                _ => self.follow(head, (x, y), v[1], From::After, false),
            }
        }
        let mut coded = [false; 6];
        let mut known = false;
        if !skipped {
            if direct {
                coded = read_coded(b, &self.codes)?;
                more = true;
            } else {
                if alone {
                    known = b.bit();
                }
                if more {
                    coded = read_coded(b, &self.codes)?;
                }
            }
        }
        self.six(b, head, (x, y), [alone; 6], coded, known, more && !alone && !skipped)
    }

    /// The vectors to the pictures before and after.
    fn guess_two(&mut self, head: &Head, (x, y): (usize, usize), d: [[i32; 2]; 2], direct: bool, alone: bool, ways: [bool; 2]) -> [Vector; 2] {
        let mb = y * self.wide + x;
        if alone {
            self.motion_two[0][mb] = [0; 2];
            self.motion_two[1][mb] = [0; 2];
            return [[0; 2]; 2];
        }
        let place = [(x, self.wide), (y, self.high)];
        let keep = |p: [i32; 2]| -> [i32; 2] {
            std::array::from_fn(|i| p[i].clamp(-60 - place[i].0 as i32 * 64, (place[i].1 as i32 - place[i].0 as i32) * 64 - 4))
        };
        let far = self.after.motion[mb];
        let mut v: [Vector; 2] = std::array::from_fn(|way| {
            let part = head.part - 256 * way as i32;
            let of = |v: i16| match head.motion {
                Motion::Quarter => (v as i32 * part + 128) >> 8,
                _ => 2 * ((v as i32 * part + 255) >> 9),
            };
            keep(far.map(of)).map(|v| v as i16)
        });
        if !direct {
            for way in 0..2 {
                if !ways[way] {
                    continue;
                }
                let m = &self.motion_two[way];
                let c = if x > 0 { m[mb - 1] } else { [0; 2] };
                let p = if y > 0 {
                    let a = m[mb - self.wide];
                    if self.wide == 1 {
                        a.map(|v| v as i32)
                    } else {
                        let corner = if x + 1 == self.wide { mb - self.wide - 1 } else { mb - self.wide + 1 };
                        std::array::from_fn(|i| middle(a[i], m[corner][i], c[i]))
                    }
                } else {
                    c.map(|v| v as i32)
                };
                v[way] = self.around_range(head, keep(p), d[way]);
            }
        }
        for way in 0..2 {
            self.motion_two[way][mb] = v[way];
        }
        v
    }

    /// 8x8 pixels that stand for themselves.
    fn stand_alone(&mut self, b: &mut Bits, head: &Head, n: usize, (x, y): (usize, usize), coded: bool, known: bool) -> Result<()> {
        let (p, bx, by) = place(n, x, y);
        let q = head.q;
        let mut dc = self.codes.dc[p.min(1)][head.dc].get(b);
        if dc < 0 {
            return err("a brightness");
        }
        if dc > 0 {
            let more = if q <= 2 { 3 - q } else { 0 };
            if dc == 119 {
                dc = b.read(8 + more as u32) as i32;
            } else if more > 0 {
                dc = (dc << more) + b.read(more as u32) as i32 - ((1 << more) - 1);
            }
            if b.bit() {
                dc = -dc;
            }
        }
        let a = &self.around[p];
        let at = (by + 1) * a.stride + bx + 1;
        let (up_ok, left_ok) = (by > 0 && a.whole[at - a.stride], bx > 0 && a.whole[at - 1]);
        let (left, corner, up) = (a.dc[at - 1] as i32, a.dc[at - 1 - a.stride] as i32, a.dc[at - a.stride] as i32);
        let from_left = !up_ok || left_ok && (up - corner).abs() <= (corner - left).abs();
        if up_ok || left_ok {
            dc += if from_left { left } else { up };
        }
        let c = &mut self.c;
        c.fill(0);
        if coded {
            let order = match head.kind {
                Kind::Whole(_) if known => 2 + from_left as usize,
                Kind::Whole(_) => 1,
                _ => 0,
            };
            let runs = &self.codes.runs[if p == 0 { head.bright } else { head.colour + 1 }];
            let mut i = 1;
            loop {
                let (last, run, v) = value(runs, b, q, &mut self.long)?;
                i += run;
                let Some(&to) = ORDERS[order].get(i) else { break };
                c[to as usize] = v as i16;
                i += 1;
                if last {
                    break;
                }
            }
        }
        if known && (up_ok || left_ok) {
            // the first row or column is the difference to the neighbour's
            for i in 1..8 {
                let (to, v) = if from_left { (i, a.ac[at - 1][i]) } else { (8 * i, a.ac[at - a.stride][8 + i]) };
                c[to] = c[to].wrapping_add(v);
            }
        }
        let a = &mut self.around[p];
        for i in 1..8 {
            (a.ac[at][i], a.ac[at][8 + i]) = (c[i], c[8 * i]);
        }
        (a.dc[at], a.whole[at], a.set[at], a.shape[at]) = (dc as i16, true, 15, WHOLE);
        for v in &mut c[1..] {
            if *v != 0 {
                *v = (*v as i32 * head.scale + if *v < 0 { -head.gap } else { head.gap }) as i16;
            }
        }
        c[0] = (dc as i16 as i32 * DC_SCALE[q as usize] as i32) as i16;
        whole(c);
        if head.smooth != Smooth::No {
            let w = self.now.planes[p].width;
            for (to, from) in self.waiting[p][8 * by * w + 8 * bx..].chunks_mut(w).zip(c.chunks(8)) {
                to[..8].copy_from_slice(from);
            }
        } else {
            put(c, 8, &mut self.now.planes[p], 8 * bx, 8 * by);
        }
        Ok(())
    }

    /// 8x8 pixels: the difference to what is there. Which quarters have some, and their shape.
    fn difference(&mut self, b: &mut Bits, head: &Head, (p, bx, by): (usize, usize, usize), how: i32, first: bool) -> Result<(u8, u8)> {
        let set = head.shape_codes;
        let mut shape = if how >= 0 {
            (how & 7) as u8
        } else {
            match self.codes.one_shape[set].get(b) {
                ..0 => return err("the shape of a block"),
                n => ONE_SHAPE[set][n as usize],
            }
        };
        // a one for each part that is not there, the first part highest
        let mut missing = 0;
        match shape {
            WHOLE => {}
            FOUR => {
                let n = self.codes.quarters[set].get(b);
                if n < 0 {
                    return err("the parts of a block");
                }
                missing = !(n + 1) & 15;
            }
            _ => {
                if head.shape.is_some() || how >= 8 && !first {
                    missing = [0, 2, 1][one_two(b)];
                } else if matches!(shape, LOWER | RIGHT) {
                    missing = 2;
                } else if matches!(shape, UPPER | LEFT) {
                    missing = 1;
                }
                shape = if shape <= FLAT { FLAT } else { TALL };
            }
        }
        let runs = &self.codes.runs[head.colour + 1];
        let c = &mut self.c;
        c.fill(0);
        let to = &mut self.now.planes[p];
        let (x, y) = (8 * bx, 8 * by);
        let (order, parts): (&[u8], _) = match shape {
            WHOLE => (&ORDERS[0], 1),
            FLAT => (&ORDER_8X4, 2),
            TALL => (&ORDER_4X8, 2),
            _ => (&ORDER_4X4, 4),
        };
        for part in 0..parts {
            if missing >> (parts - 1 - part) & 1 != 0 {
                continue;
            }
            let (px, py) = match shape {
                FLAT => (0, 4 * part),
                TALL => (4 * part, 0),
                _ => (4 * (part & 1), 4 * (part >> 1)),
            };
            let at = 8 * py + px;
            let mut i = 0;
            loop {
                let (last, run, v) = value(runs, b, head.q, &mut self.long)?;
                i += run;
                let Some(&o) = order.get(i) else { break };
                c[at + o as usize] = (v * head.scale + if v < 0 { -head.gap } else { head.gap }) as i16;
                i += 1;
                if last {
                    break;
                }
            }
            let (x, y) = (x + px, y + py);
            match shape {
                WHOLE => add_8x8(c, i == 1, to, x, y),
                FLAT => add_8x4(c, at, i == 1, to, x, y),
                TALL => add_4x8(c, at, i == 1, to, x, y),
                _ => add_4x4(c, at, i == 1, to, x, y),
            }
        }
        let there = match shape {
            WHOLE => 15,
            FLAT => 15 & !((missing & 2) * 6 + (missing & 1) * 3),
            TALL => 15 & !(missing * 5),
            _ => 15 & !missing,
        };
        Ok((there as u8, shape))
    }

    /// Smooths the edges between blocks that stand for themselves and makes pixels of them.
    fn smooth(&mut self, head: &Head) {
        for p in 0..3 {
            let (a, s, to) = (&self.around[p], &mut self.waiting[p], &mut self.now.planes[p]);
            let (w, wide, high) = (to.width, to.width / 8, to.height / 8);
            let part = if p == 0 { 2 } else { 1 };
            let alone = |x: usize, y: usize| {
                a.whole[(y + 1) * a.stride + x + 1] && (head.smooth == Smooth::All || head.marked.kept(y / part * self.wide + x / part))
            };
            for y in 0..high {
                for x in 1..wide {
                    if alone(x - 1, y) && alone(x, y) {
                        pixels::smooth(s, 8 * y * w + 8 * x, 1, w);
                    }
                }
            }
            for y in 0..high {
                for x in 0..wide {
                    if y > 0 && alone(x, y - 1) && alone(x, y) {
                        pixels::smooth(s, 8 * y * w + 8 * x, w, 1);
                    }
                }
            }
            for y in 0..high {
                for x in 0..wide {
                    if a.whole[(y + 1) * a.stride + x + 1] {
                        put(&s[8 * y * w + 8 * x..], w, to, 8 * x, 8 * y);
                    }
                }
            }
        }
    }

    /// Hides all edges between blocks: first those above each other, then those beside each other.
    fn deblock_all(&mut self, q: i32) {
        for p in &mut self.now.planes {
            let (w, h) = (p.width, p.height);
            for y in (8..h).step_by(8) {
                deblock(&mut p.data, y * w, w, 1, w, q);
            }
            for y in (0..h).step_by(8) {
                for x in (8..w).step_by(8) {
                    deblock(&mut p.data, y * w + x, 1, w, 8, q);
                }
            }
        }
    }

    /// Hides those edges where something differs.
    fn deblock_some(&mut self, q: i32) {
        for (i, p) in self.now.planes.iter_mut().enumerate() {
            let a = &self.around[i];
            let motion = if i == 0 { &self.motion } else { &self.motion_colour };
            let (w, h) = (p.width, p.height);
            let (wide, high) = (w / 8, h / 8);
            for down in [true, false] {
                // from one block to the next, in pixels and in blocks
                let (over, along) = if down { (w, 1) } else { (1, w) };
                let (next, next_motion) = if down { (a.stride, wide) } else { (1, 1) };
                // which quarters lie at the edge: of the first block, how far those of the second are,
                // and the two halves of the edge
                let (at_edge, moved, halves, own) = if down { (3, 2, [2, 1], [10, 5]) } else { (5, 1, [4, 1], [12, 3]) };
                for y in 0..high {
                    for x in 0..wide {
                        if if down { y + 1 == high } else { x + 1 == wide } {
                            continue;
                        }
                        let (at, m) = ((y + 1) * a.stride + x + 1, y * wide + x);
                        let edge = 8 * y * w + 8 * x + 8 * over;
                        if a.whole[at] || a.whole[at + next] || motion[m] != motion[m + next_motion] {
                            deblock(&mut p.data, edge, over, along, 8, q);
                            continue;
                        }
                        let some = (a.set[at] | a.set[at + next] >> moved) & at_edge;
                        for (half, bit) in halves.into_iter().enumerate() {
                            if some & bit != 0 {
                                deblock(&mut p.data, edge + 4 * half * along, over, along, 4, q);
                            }
                        }
                    }
                }
                let inner = if down { FLAT } else { TALL };
                for y in 0..high {
                    for x in 0..wide {
                        let at = (y + 1) * a.stride + x + 1;
                        if a.shape[at] != FOUR && a.shape[at] != inner {
                            continue;
                        }
                        for (half, bits) in own.into_iter().enumerate() {
                            if a.set[at] & bits != 0 {
                                deblock(&mut p.data, 8 * y * w + 8 * x + 4 * over + 4 * half * along, over, along, 4, q);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The vectors of four blocks of 8x8 without those that stand for themselves.
struct Vec4 {
    v: [Vector; 4],
    n: usize,
}

impl Vec4 {
    fn of(v: &[Vector; 4], alone: &[bool; 6]) -> Vec4 {
        let mut new = Vec4 { v: [[0; 2]; 4], n: 0 };
        for (v, alone) in v.iter().zip(alone) {
            if !alone {
                new.v[new.n] = *v;
                new.n += 1;
            }
        }
        new
    }

    fn middle(&self) -> Option<Vector> {
        let v = &self.v;
        let of = |i: usize| match self.n {
            4 => middle_of_four(v.map(|v| v[i] as i32)),
            3 => middle(v[0][i], v[1][i], v[2][i]),
            _ => (v[0][i] as i32 + v[1][i] as i32) / 2,
        };
        (self.n > 1).then(|| [of(0) as i16, of(1) as i16])
    }
}

/// 8x8 pixels of a colour.
fn colour_part(from: &Plane, (w, h): (usize, usize), (x, y): (usize, usize), v: Vector, down: bool) -> [[u8; 8]; 8] {
    let [vx, vy] = v.map(|v| v as i32);
    let sx = (8 * x as i32 + (vx >> 2)).clamp(-8, w as i32);
    let sy = (8 * y as i32 + (vy >> 2)).clamp(-8, h as i32);
    eighths(&from.part_of(w, h, sx, sy), (vx & 3) as u32 * 2, (vy & 3) as u32 * 2, down)
}
