// SPDX-License-Identifier: GPL-3.0-or-later
//
// Ported from FFmpeg 6.1.1, https://ffmpeg.org, libavcodec/smacker.c and libavformat/smacker.c:
// Copyright (c) 2006 Konstantin Shishkov. Published there under the GNU Lesser General Public
// License, version 2.1 or later, which allows the use under this project's licence.

//! Smacker (`.smk`): 256 colours, blocks of 4x4 pixels, sound in every picture. The intro of
//! Settlers II's Gold Edition.

use super::{Picture, Sound};
use crate::bink::bits::Bits;
use crate::{Error, Result};

fn err<T>(m: &str) -> Result<T> {
    Err(Error::Invalid(format!("Smacker: {m}")))
}

/// The six bits of a colour in the file as eight.
fn six(v: u8) -> u8 {
    let v = (v & 63) as u32;
    (v * 4 + v / 16) as u8
}

const RUNS: [usize; 64] = {
    let mut runs = [0; 64];
    let mut i = 0;
    while i < 64 {
        runs[i] = if i < 59 { i + 1 } else { 128 << (i - 59) };
        i += 1;
    }
    runs
};

/// A branch in a tree: the other bits say how far the way of a 1 is.
const NODE: u32 = 0x8000_0000;

/// A code for bytes. (No code at all, or a single one that takes no bits, is allowed.)
struct Bytes {
    /// Branches: where 0 and 1 lead; from 0x8000 on it is a byte.
    nodes: Vec<[u16; 2]>,
    root: u16,
}

impl Bytes {
    fn none() -> Self {
        Bytes { nodes: Vec::new(), root: 0x8000 }
    }

    fn read(b: &mut Bits) -> Result<Self> {
        let mut t = Bytes::none();
        let mut leaves = 0;
        t.root = t.branch(b, 0, &mut leaves)?;
        Ok(t)
    }

    fn branch(&mut self, b: &mut Bits, depth: u32, leaves: &mut u32) -> Result<u16> {
        if depth > 27 || b.left() < 9 {
            return err("a tree of bytes is too deep");
        }
        if !b.bit() {
            *leaves += 1;
            return if *leaves > 256 { err("a tree of bytes is too large") } else { Ok(0x8000 | b.read(8) as u16) };
        }
        let at = self.nodes.len();
        self.nodes.push([0; 2]);
        for way in 0..2 {
            self.nodes[at][way] = self.branch(b, depth + 1, leaves)?;
        }
        Ok(at as u16)
    }

    #[inline]
    fn get(&self, b: &mut Bits) -> u8 {
        let mut at = self.root;
        while at < 0x8000 {
            at = self.nodes[at as usize][b.bit() as usize];
        }
        at as u8
    }
}

/// A code for two bytes at once, with places for the last three values.
struct Words {
    table: Vec<u32>,
    last: [usize; 3],
}

struct Growing<'a> {
    bytes: &'a [Bytes; 2],
    escapes: [u32; 3],
    size: usize,
    table: Vec<u32>,
    last: [Option<usize>; 3],
}

impl Growing<'_> {
    /// How many entries the branch has.
    fn branch(&mut self, b: &mut Bits, depth: u32) -> Result<u32> {
        if depth > 500 || self.table.len() >= self.size || b.left() == 0 {
            return err("a tree is too large");
        }
        if !b.bit() {
            let mut v = self.bytes[0].get(b) as u32;
            v |= (self.bytes[1].get(b) as u32) << 8;
            if let Some(i) = self.escapes.iter().position(|&e| e == v) {
                self.last[i] = Some(self.table.len());
                v = 0;
            }
            self.table.push(v);
            return Ok(1);
        }
        let at = self.table.len();
        self.table.push(0);
        let zero = self.branch(b, depth + 1)?;
        self.table[at] = NODE | zero;
        Ok(zero + 1 + self.branch(b, depth + 1)?)
    }
}

impl Words {
    fn read(b: &mut Bits, size: u32) -> Result<Self> {
        if !b.bit() {
            return Ok(Words { table: vec![0; 2], last: [1; 3] });
        }
        let mut bytes = [Bytes::none(), Bytes::none()];
        for t in &mut bytes {
            if b.bit() {
                *t = Bytes::read(b)?;
                b.skip(1);
            }
        }
        let escapes = [b.read(16), b.read(16), b.read(16)];
        let mut g = Growing { bytes: &bytes, escapes, size: (size as usize).div_ceil(4), table: Vec::new(), last: [None; 3] };
        g.branch(b, 0)?;
        b.skip(1);
        let mut last = [0; 3];
        for (to, from) in last.iter_mut().zip(g.last) {
            *to = from.unwrap_or_else(|| {
                g.table.push(0);
                g.table.len() - 1
            });
        }
        Ok(Words { table: g.table, last })
    }

    fn reset(&mut self) {
        for i in self.last {
            self.table[i] = 0;
        }
    }

    #[inline]
    fn get(&mut self, b: &mut Bits) -> Result<u32> {
        let mut at = 0;
        while self.table[at] & NODE != 0 {
            if b.left() == 0 {
                return err("a picture ends too early");
            }
            if b.bit() {
                at += (self.table[at] & !NODE) as usize;
            }
            at += 1;
        }
        let v = self.table[at];
        let [a, b, c] = self.last;
        if v != self.table[a] {
            self.table[c] = self.table[b];
            self.table[b] = self.table[a];
            self.table[a] = v;
        }
        Ok(v)
    }
}

#[derive(Clone, Copy)]
struct Track {
    sound: Sound,
    packed: bool,
    wide: bool,
}

pub struct Smacker {
    data: Vec<u8>,
    pub width: usize,
    pub height: usize,
    /// The pictures are to be shown at twice their height.
    pub tall: bool,
    /// Seconds for each picture.
    pub step: f64,
    four: bool,
    sizes: Vec<u32>,
    kinds: Vec<u8>,
    tracks: [Option<Track>; 7],
    /// Mono patterns, their colours, single pixels, kinds of blocks.
    trees: [Words; 4],
    palette: [[u8; 3]; 256],
    pixels: Vec<u8>,
    at: usize,
    index: usize,
}

fn u32_at(d: &[u8], o: usize) -> Result<u32> {
    d.get(o..).and_then(|d| d.first_chunk()).map(|b| u32::from_le_bytes(*b)).ok_or(Error::Eof(o))
}

impl Smacker {
    pub fn parse(data: Vec<u8>) -> Result<Smacker> {
        if data.len() < 104 || !matches!(&data[..4], b"SMK2" | b"SMK4") {
            return err("not such a file");
        }
        let (width, height) = (u32_at(&data, 4)? as usize, u32_at(&data, 8)? as usize);
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return err("the size of the picture");
        }
        let flags = u32_at(&data, 20)?;
        let frames = u32_at(&data, 12)? as usize + (flags & 1) as usize;
        // (milliseconds, or hundredths of them if it is negative)
        let step = match u32_at(&data, 16)? as i32 {
            0 => 0.1,
            s if s < 0 => s.unsigned_abs() as f64 / 100_000.0,
            s => s as f64 / 1000.0,
        };
        let trees = u32_at(&data, 52)? as usize;
        let mut tracks = [None; 7];
        for (i, t) in tracks.iter_mut().enumerate() {
            let v = u32_at(&data, 72 + i * 4)?;
            let (rate, kind) = (v & 0xff_ffff, v >> 24);
            // (sound as in Bink: none of these games has it)
            if rate != 0 && kind & 0x0c == 0 {
                let sound = Sound { rate, channels: 1 + (kind & 0x10 != 0) as usize };
                *t = Some(Track { sound, packed: kind & 0x80 != 0, wide: kind & 0x20 != 0 });
            }
        }
        let list = 104;
        let end = frames.checked_mul(5).map_or(usize::MAX, |n| n + list);
        let Some(rest) = data.get(end..).filter(|r| r.len() >= trees) else { return err("the list of pictures is cut off") };
        let sizes = data[list..].chunks_exact(4).take(frames).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
        let kinds = data[list + frames * 4..end].to_vec();
        let mut b = Bits::new(&rest[..trees]);
        let mut tree = |i: usize| Words::read(&mut b, u32_at(&data, 56 + i * 4)?);
        let trees4 = [tree(0)?, tree(1)?, tree(2)?, tree(3)?];
        Ok(Smacker {
            width,
            height,
            tall: flags & 6 != 0,
            step,
            four: data[3] == b'4',
            sizes,
            kinds,
            tracks,
            trees: trees4,
            palette: [[0; 3]; 256],
            pixels: vec![0; width * height],
            at: end + trees,
            index: 0,
            data,
        })
    }

    pub fn frames(&self) -> usize {
        self.sizes.len()
    }

    pub fn sound(&self) -> Option<Sound> {
        self.tracks[0].map(|t| t.sound)
    }

    /// The next picture; the sound that comes with it is put at the end of `pcm`.
    pub fn next(&mut self, pcm: &mut Vec<f32>) -> Result<Option<Picture>> {
        let Some(size) = self.sizes.get(self.index).map(|s| (s & !3) as usize) else { return Ok(None) };
        let (from, kind) = (self.at, self.kinds[self.index]);
        let index = self.index;
        self.index += 1;
        self.at = from.saturating_add(size);
        let Some(mut part) = self.data.get(from..self.at) else { return Ok(None) };
        if kind & 1 != 0 {
            let len = part.first().map_or(0, |&n| n as usize * 4);
            if len == 0 || len > part.len() {
                return err("a palette");
            }
            new_palette(&mut self.palette, &part[1..len])?;
            part = &part[len..];
        }
        for i in 0..7 {
            if kind & (2 << i) == 0 {
                continue;
            }
            let len = u32_at(part, 0)? as usize;
            if len < 4 || len > part.len() {
                return err("the size of a sound");
            }
            if let (0, Some(t)) = (i, self.tracks[i]) {
                sound(&part[4..len], t, pcm)?;
            }
            part = &part[len..];
        }
        blocks(&mut self.pixels, (self.width, self.height), &mut self.trees, self.four, part)?;
        Ok(Some(Picture::from_colours(index as f64 * self.step, self.width, self.height, &self.pixels, &self.palette)))
    }

    /// The numbers of the colours and the colours, for the tests.
    pub fn raw(&self) -> (&[u8], &[[u8; 3]; 256]) {
        (&self.pixels, &self.palette)
    }
}

fn new_palette(palette: &mut [[u8; 3]; 256], data: &[u8]) -> Result<()> {
    let old = *palette;
    let mut d = data.iter().copied();
    let mut to = 0;
    while to < 256 {
        let Some(t) = d.next() else { return err("a palette is cut off") };
        if t & 0x80 != 0 {
            to += (t & 0x7f) as usize + 1;
        } else if t & 0x40 != 0 {
            let (from, n) = (d.next().unwrap_or(0) as usize, (t & 0x3f) as usize + 1);
            let Some(from) = old.get(from..from + n) else { return err("a palette copies too much") };
            for (a, b) in palette[to..].iter_mut().zip(from) {
                *a = *b;
            }
            to += n;
        } else {
            palette[to] = [six(t), six(d.next().unwrap_or(0)), six(d.next().unwrap_or(0))];
            to += 1;
        }
    }
    Ok(())
}

fn blocks(pixels: &mut [u8], (width, height): (usize, usize), trees: &mut [Words; 4], four: bool, data: &[u8]) -> Result<()> {
    let [maps, colours, full, kinds] = trees;
    for t in [&mut *maps, &mut *colours, &mut *full, &mut *kinds] {
        t.reset();
    }
    let mut b = Bits::new(data);
    let (across, down) = (width / 4, height / 4);
    let mut n = 0;
    while n < across * down {
        let kind = kinds.get(&mut b)?;
        let end = (n + RUNS[(kind >> 2) as usize & 63]).min(across * down);
        let mut mode = 0;
        if kind & 3 == 1 && four {
            mode = if b.bit() { 1 } else { 2 * b.bit() as u32 };
        }
        while n < end {
            let at = n / across * 4 * width + n % across * 4;
            n += 1;
            let mut row = |y: usize, p: [u8; 4]| pixels[at + y * width..][..4].copy_from_slice(&p);
            match kind & 3 {
                0 => {
                    let two = (colours.get(&mut b)? as u16).to_le_bytes();
                    let map = maps.get(&mut b)?;
                    for y in 0..4 {
                        row(y, std::array::from_fn(|x| two[(map >> (y * 4 + x)) as usize & 1]));
                    }
                }
                1 => {
                    let mut two = || Ok::<_, Error>((full.get(&mut b)? as u16).to_le_bytes());
                    match mode {
                        0 => {
                            for y in 0..4 {
                                let (r, l) = (two()?, two()?);
                                row(y, [l[0], l[1], r[0], r[1]]);
                            }
                        }
                        1 => {
                            for y in [0, 2] {
                                let [l, r] = two()?;
                                row(y, [l, l, r, r]);
                                row(y + 1, [l, l, r, r]);
                            }
                        }
                        _ => {
                            for y in [0, 2] {
                                let (r, l) = (two()?, two()?);
                                row(y, [l[0], l[1], r[0], r[1]]);
                                row(y + 1, [l[0], l[1], r[0], r[1]]);
                            }
                        }
                    }
                }
                2 => {}
                _ => (0..4).for_each(|y| row(y, [(kind >> 8) as u8; 4])),
            }
        }
    }
    Ok(())
}

fn sound(data: &[u8], t: Track, pcm: &mut Vec<f32>) -> Result<()> {
    let byte = |v: u8| (v as f32 - 128.0) / 128.0;
    let word = |v: u16| v as i16 as f32 / 32768.0;
    if !t.packed {
        if t.wide {
            pcm.extend(data.chunks_exact(2).map(|c| word(u16::from_le_bytes([c[0], c[1]]))));
        } else {
            pcm.extend(data.iter().map(|&v| byte(v)));
        }
        return Ok(());
    }
    let size = u32_at(data, 0)? as usize;
    if size > 1 << 24 {
        return err("a sound is too large");
    }
    let mut b = Bits::new(&data[4..]);
    if !b.bit() {
        return Ok(());
    }
    let (stereo, wide) = (b.bit(), b.bit());
    let channels = 1 + stereo as usize;
    if channels != t.sound.channels || wide != t.wide || !size.is_multiple_of(channels * (1 + wide as usize)) {
        return err("a sound is not of the kind of its track");
    }
    let mut trees = Vec::with_capacity(4);
    for _ in 0..channels << wide as u32 {
        b.skip(1);
        trees.push(Bytes::read(&mut b)?);
        b.skip(1);
    }
    let mut now = [0u16; 2];
    for v in now[..channels].iter_mut().rev() {
        *v = if wide { (b.read(16) as u16).swap_bytes() } else { b.read(8) as u16 };
    }
    let n = size >> wide as u32;
    for i in 0..n {
        let c = i % channels;
        if i >= channels {
            if b.pos() > b.len() {
                return err("a sound ends too early");
            }
            // (wrapping is meant)
            let mut v = trees[c << wide as u32].get(&mut b) as u16;
            if wide {
                v |= (trees[2 * c + 1].get(&mut b) as u16) << 8;
            }
            now[c] = now[c].wrapping_add(v);
        }
        pcm.push(if wide { word(now[c]) } else { byte(now[c] as u8) });
    }
    Ok(())
}
