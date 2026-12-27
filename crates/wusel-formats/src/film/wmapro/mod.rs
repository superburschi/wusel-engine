// SPDX-License-Identifier: GPL-3.0-or-later
//
// Ported from FFmpeg 6.1.1, https://ffmpeg.org, libavcodec/wmaprodec.c and wma.c:
// Copyright (c) 2007 Baptiste Coudurier, Benjamin Larsson, Ulion, Copyright (c) 2008-2011 Sascha
// Sommer, Benjamin Larsson, Copyright (c) 2002-2007 The FFmpeg Project. Published there under the
// GNU Lesser General Public License, version 2.1 or later, which allows the use under this
// project's licence.

//! Windows Media Audio Professional with one or two channels: the sound of Settlers I's intro and
//! of the German films of Settlers III in the History Edition.

mod tables;

use super::bits::{Bits, Vlc};
use crate::{Error, Result};
use std::f64::consts::PI;
use tables::*;

fn err<T>(m: &str) -> Result<T> {
    Err(Error::Invalid(format!("WMA: {m}")))
}

struct Codes {
    scale: Vlc,
    scale_runs: Vlc,
    /// For blocks with little and with much in them.
    values: [Vlc; 2],
    four: Vlc,
    two: Vlc,
    one: Vlc,
}

/// What is the same for all blocks of one length.
struct Length {
    len: usize,
    /// Borders of the bands.
    bands: Vec<usize>,
    /// For each other length: the band there that lies where the band here does.
    same: Vec<Vec<usize>>,
    waves: Waves,
    /// Sine from 0 to 90 degrees.
    window: Vec<f32>,
}

#[derive(Clone, Default)]
struct Channel {
    before: usize,
    blocks: Vec<usize>,
    block: usize,
    done: usize,
    quant: i32,
    /// The scales are those of the block before, moved to this one's bands.
    again: bool,
    step: i32,
    scales: Vec<i32>,
    sent: Vec<i32>,
    /// Length for which they were sent.
    sent_for: usize,
    present: bool,
    in_groups: usize,
    values: Vec<f32>,
    out: Vec<f32>,
}

pub struct WmaPro {
    codes: Box<Codes>,
    /// From the longest to the shortest.
    lengths: Vec<Length>,
    channels: Vec<Channel>,
    /// Bytes of a packet.
    packet: usize,
    size_bits: u32,
    len: usize,
    range: bool,
    bits: i32,
    /// The beginning of a frame that ends in the next packet, and its bits.
    begun: Vec<u8>,
    begun_bits: usize,
    /// Number of the last packet.
    last: Option<u32>,
    first: bool,
}

impl WmaPro {
    /// `extra`: from the file's header.
    pub fn new(rate: u32, channels: usize, packet: usize, extra: &[u8]) -> Result<WmaPro> {
        if extra.len() < 18 || packet < 16 || !(1..=2).contains(&channels) || !(8000..=48000).contains(&rate) {
            return err("a kind of sound that is not known");
        }
        let bits = u16::from_le_bytes([extra[0], extra[1]]) as i32;
        let flags = u16::from_le_bytes([extra[14], extra[15]]);
        // (frames without their length: none of the films has them)
        if !(1..=32).contains(&bits) || flags & 0x40 == 0 {
            return err("a kind of sound that is not known");
        }
        let len_bits = if rate <= 16000 { 9 } else if rate <= 22050 { 10 } else { 11 } + [0, 1, -1, -2][(flags >> 1) as usize & 3];
        let len = 1usize << len_bits;
        let most = (flags as usize >> 3) & 7;
        if most > 5 || len >> most < 64 {
            return err("blocks that are too small");
        }
        let borders = |len: usize| {
            let mut bands = vec![0];
            for b in BORDERS {
                let to = ((len as u32 * 2 * b / rate + 2) & !3) as usize;
                if to > bands[bands.len() - 1] {
                    bands.push(to);
                }
                if to >= len {
                    break;
                }
            }
            if bands.len() == 1 {
                bands.push(len);
            }
            *bands.last_mut().unwrap() = len;
            bands
        };
        let all: Vec<Vec<usize>> = (0..=most).map(|i| borders(len >> i)).collect();
        let lengths = all.iter().enumerate().map(|(i, bands)| {
            let middle = |b: &[usize]| ((b[0] + b[1] - 1) << i) >> 1;
            let there = |x: usize, at: usize| (0..all[x].len() - 2).find(|&v| all[x][v + 1] << x >= at).unwrap_or(all[x].len() - 2);
            let n = len >> i;
            Length {
                len: n,
                same: (0..=most).map(|x| bands.windows(2).map(|b| there(x, middle(b))).collect()).collect(),
                bands: bands.clone(),
                waves: Waves::new(n, 2.0 / n as f64 / 2f64.powi(bits - 1)),
                window: (0..n).map(|i| ((i as f64 + 0.5) * PI / (2 * n) as f64).sin() as f32).collect(),
            }
        });
        let pairs = |t: &[[u8; 2]], less: i16| Vlc::in_order(t.iter().map(|c| (c[1], c[0] as i16 - less)));
        let codes = Codes {
            scale: pairs(&SCALE, 60),
            scale_runs: pairs(&SCALE_RUNS, 0),
            values: [Vlc::in_order(SPARSE_LEN.into_iter().zip(SPARSE_CODE.map(|v| v as i16))), pairs(&DENSE_CODE, 0)],
            four: Vlc::in_order(FOUR_LEN.into_iter().zip(FOUR.map(|v| v as i16 - 1))),
            two: pairs(&TWO, 1),
            one: pairs(&ONE, 0),
        };
        let channel = Channel { before: len, out: vec![0.0; len + len / 2], values: vec![0.0; len], ..Default::default() };
        Ok(WmaPro {
            codes: Box::new(codes),
            lengths: lengths.collect(),
            channels: vec![channel; channels],
            packet,
            size_bits: packet.ilog2() + 4,
            len,
            range: flags & 0x80 != 0,
            bits,
            begun: Vec::new(),
            begun_bits: 0,
            last: None,
            first: true,
        })
    }

    /// The sound of one or more packets at the end of `pcm`. After an error it goes on with the
    /// next ones.
    pub fn decode(&mut self, data: &[u8], pcm: &mut Vec<f32>) -> Result<()> {
        let mut good = Ok(());
        for p in data.chunks_exact(self.packet) {
            if let Err(e) = self.one(p, pcm) {
                (self.last, self.begun_bits) = (None, 0);
                good = Err(e);
            }
        }
        good
    }

    fn one(&mut self, p: &[u8], pcm: &mut Vec<f32>) -> Result<()> {
        let mut b = Bits::new(p);
        let number = b.read(4);
        b.skip(2);
        let before = b.read(self.size_bits) as usize;
        let whole = self.last.is_some_and(|l| (l + 1) & 15 == number);
        self.last = Some(number);
        let left = b.left().max(0) as usize;
        let mut done = before >= left;
        if before > 0 {
            self.keep(&mut b, before.min(left));
            if whole {
                let data = std::mem::take(&mut self.begun);
                let r = self.frame(&mut Bits::new(&data), self.begun_bits, pcm);
                self.begun = data;
                r?;
            }
        }
        while !done {
            let left = b.left().max(0) as usize;
            let size = b.peek(self.size_bits) as usize;
            if left <= self.size_bits as usize || size == 0 || size > left {
                break;
            }
            let end = b.pos() + size;
            done = !self.frame(&mut b, end, pcm)?;
        }
        self.begun.clear();
        self.begun_bits = 0;
        let left = b.left().max(0) as usize;
        self.keep(&mut b, left);
        Ok(())
    }

    fn keep(&mut self, b: &mut Bits, mut n: usize) {
        while n > 0 {
            let used = self.begun_bits % 8;
            let now = n.min(8 - used);
            let v = (b.read(now as u32) << (8 - used - now)) as u8;
            if used == 0 { self.begun.push(v) } else { *self.begun.last_mut().unwrap() |= v }
            self.begun_bits += now;
            n -= now;
        }
    }

    /// Whether another one follows in the packet.
    fn frame(&mut self, b: &mut Bits, end: usize, pcm: &mut Vec<f32>) -> Result<bool> {
        let from = b.pos();
        let size = b.read(self.size_bits) as usize;
        self.blocks(b)?;
        if self.channels.len() > 1 && b.bit() && b.bit() {
            b.skip(4 * self.channels.len() * self.channels.len());
        }
        if self.range {
            b.skip(8);
        }
        let mut cut = [0; 2];
        if b.bit() {
            for c in &mut cut {
                if b.bit() {
                    *c = b.read(self.len.ilog2() + 1) as usize;
                }
            }
        }
        for c in &mut self.channels {
            (c.done, c.block, c.again) = (0, 0, false);
        }
        while self.channels.iter().any(|c| c.done < self.len) {
            self.block(b, end)?;
        }
        if size != b.pos() - from + 2 {
            return err("a frame has another length than it says");
        }
        b.skip(1);
        if !self.first {
            let n = self.channels.len();
            let keep = cut[0].min(self.len)..self.len - cut[1].min(self.len);
            for i in keep {
                pcm.extend((0..n).map(|c| self.channels[c].out[i]));
            }
        }
        self.first = false;
        for c in &mut self.channels {
            c.out.copy_within(self.len.., 0);
        }
        Ok(b.bit())
    }

    /// How each channel's frame is cut into blocks.
    fn blocks(&mut self, b: &mut Bits) -> Result<()> {
        let n = self.channels.len();
        let shortest = self.lengths[self.lengths.len() - 1].len;
        self.channels.iter_mut().for_each(|c| c.blocks.clear());
        let alike = self.lengths.len() == 1 || b.bit();
        let mut sum = vec![0; n];
        let mut open = n;
        let mut least = 0;
        while least < self.len {
            let has: Vec<bool> = sum.iter().map(|&s| s == least && (alike || open == 1 || least == self.len - shortest || b.bit())).collect();
            let len = if least == self.len - shortest {
                shortest
            } else {
                let most = self.lengths.len() as u32 - 1;
                let bits = if most == 0 { 1 } else { most.ilog2() + 1 };
                // (with 4 or 16 of the shortest one bit says that it is the longest)
                let shorter = if most == 2 || most == 4 { if b.bit() { 1 + b.read(bits - 1) } else { 0 } } else { b.read(bits) };
                match self.lengths.get(shorter as usize) {
                    Some(l) => l.len,
                    None => return err("the length of a block"),
                }
            };
            least += len;
            for (c, has) in has.into_iter().enumerate() {
                if has {
                    sum[c] += len;
                    self.channels[c].blocks.push(len);
                    if sum[c] > self.len {
                        return err("the blocks are longer than the frame");
                    }
                } else if sum[c] <= least {
                    if sum[c] < least {
                        open = 0;
                        least = sum[c];
                    }
                    open += 1;
                }
            }
        }
        Ok(())
    }

    fn block(&mut self, b: &mut Bits, end: usize) -> Result<()> {
        let next = |c: &Channel| (c.done, c.blocks.get(c.block).copied().unwrap_or(0));
        let (at, len) = self.channels.iter().map(next).min_by_key(|n| n.0).unwrap();
        let Some(li) = self.lengths.iter().position(|l| l.len == len) else { return err("the blocks of a frame") };
        let which: Vec<usize> = (0..self.channels.len()).filter(|&c| next(&self.channels[c]) == (at, len)).collect();
        for &c in &which {
            self.channels[c].done += len;
        }
        if b.bit() {
            let mut fill = b.read(2) as usize;
            if fill == 0 {
                let n = b.read(4);
                fill = b.read(n) as usize + 1;
            }
            b.skip(fill);
            if b.pos() > end {
                return err("a frame ends too early");
            }
        }
        if b.bit() {
            return err("something nobody has seen yet");
        }
        // both channels as their middle and difference, and in which bands
        let bands = self.lengths[li].bands.len() - 1;
        let mut together = None;
        if self.channels.len() == 2 {
            if b.bit() {
                return err("something nobody has seen yet");
            }
            if which.len() == 2 {
                if b.bit() {
                    if b.bit() {
                        return err("something nobody has seen yet");
                    }
                } else {
                    let all = b.bit();
                    together = Some((0..bands).map(|_| all || b.bit()).collect::<Vec<bool>>());
                }
            }
        }
        let mut any = false;
        for &c in &which {
            self.channels[c].present = b.bit();
            any |= self.channels[c].present;
        }
        let mut told = false;
        if any {
            told = b.bit();
            for &c in &which {
                self.channels[c].in_groups = if told { (b.read(len.div_ceil(4).ilog2() + 1) as usize) << 2 } else { len };
                if self.channels[c].in_groups > len {
                    return err("too much in a block");
                }
            }
            let mut quant = (90 * self.bits) >> 4;
            let step = b.signed(6);
            quant += step;
            if step == -32 || step == 31 {
                let mut more = 0;
                let mut last = step;
                while b.pos() + 5 < end {
                    last = b.read(5) as i32;
                    if last != 31 {
                        break;
                    }
                    more += 31;
                }
                quant += if step == 31 { more + last } else { -(more + last) };
            }
            let bits = if which.len() == 1 { 0 } else { b.read(3) };
            for &c in &which {
                let louder = which.len() > 1 && b.bit();
                self.channels[c].quant = quant + if louder { b.read(bits) as i32 + 1 } else { 0 };
            }
            for &c in &which {
                self.scales(b, c, li)?;
            }
        }
        for &c in &which {
            let ch = &mut self.channels[c];
            ch.values[..len].fill(0.0);
            if ch.present && b.pos() < end {
                values(&self.codes, b, &mut ch.values[..len], ch.in_groups, told)?;
            }
        }
        let l = &self.lengths[li];
        if any {
            if let (Some(on), [one, two]) = (&together, &mut self.channels[..]) {
                for (r, on) in l.bands.windows(2).zip(on) {
                    for (a, b) in one.values[r[0]..r[1]].iter_mut().zip(&mut two.values[r[0]..r[1]]) {
                        (*a, *b) = if *on { (*a - *b, *a + *b) } else { (*a * (181.0 / 128.0), *b * (181.0 / 128.0)) };
                    }
                }
            }
        }
        for &c in &which {
            let ch = &mut self.channels[c];
            let from = at + self.len / 2;
            if any {
                let top = ch.scales.iter().copied().max().unwrap_or(0);
                for (r, &s) in l.bands.windows(2).zip(&ch.scales) {
                    let louder = 10f64.powf((ch.quant - (top - s) * ch.step) as f64 / 20.0) as f32;
                    ch.values[r[0]..r[1]].iter_mut().for_each(|v| *v *= louder);
                }
                l.waves.make(&ch.values[..len], &mut ch.out[from..from + len]);
            } else {
                ch.out[from..from + len].fill(0.0);
            }
            // the end of the block before and the beginning of this one lie over each other
            let short = ch.before.min(len);
            let window = self.lengths.iter().find(|l| l.len == short).map_or(&[][..], |l| &l.window);
            let over = &mut ch.out[from - short / 2..from + short / 2];
            for i in 0..short / 2 {
                let j = short - 1 - i;
                let (a, b) = (over[i], over[j]);
                over[i] = a * window[j] - b * window[i];
                over[j] = a * window[i] + b * window[j];
            }
            ch.before = len;
            ch.block += 1;
        }
        Ok(())
    }

    fn scales(&mut self, b: &mut Bits, c: usize, li: usize) -> Result<()> {
        let ch = &mut self.channels[c];
        let l = &self.lengths[li];
        let n = l.bands.len() - 1;
        if ch.again {
            ch.scales = l.same[ch.sent_for].iter().map(|&i| ch.sent[i]).collect();
        } else {
            ch.scales.resize(n, 0);
        }
        if ch.block > 0 && !b.bit() {
            return Ok(());
        }
        if !ch.again {
            ch.step = b.read(2) as i32 + 1;
            let mut v = 45 / ch.step;
            for s in &mut ch.scales {
                v += self.codes.scale.get(b);
                *s = v;
            }
        } else {
            let mut i = 0;
            while i < n {
                let (skip, v, plus) = match self.codes.scale_runs.get(b) {
                    0 => {
                        let code = b.read(14) as usize;
                        ((code & 63) >> 1, (code >> 6) as i32, code & 1 != 0)
                    }
                    1 => break,
                    c @ 2.. => (SCALE_RUN[c as usize] as usize, SCALE_LEVEL[c as usize] as i32, b.bit()),
                    _ => return err("a scale"),
                };
                i += skip;
                let Some(s) = ch.scales.get_mut(i) else { return err("too many scales") };
                *s += if plus { v } else { -v };
                i += 1;
            }
        }
        ch.sent.clone_from(&ch.scales);
        (ch.sent_for, ch.again) = (li, true);
        Ok(())
    }
}

/// A number too large for its code.
fn large(b: &mut Bits) -> u32 {
    let n = [8, 16, 24, 31][b.unary(false, 3) as usize];
    b.read(n)
}

/// What is in a block: first in groups of four, then with runs of zeros.
fn values(codes: &Codes, b: &mut Bits, to: &mut [f32], in_groups: usize, told: bool) -> Result<()> {
    let len = to.len();
    let dense = b.bit();
    let mut at = 0;
    let mut zeros = 0;
    let mut sparse = false;
    while (told || !sparse) && at + 3 < in_groups {
        let four = codes.four.get(b);
        let mut v = [12, 8, 4, 0].map(|s| (four >> s & 15) as u32);
        if four < 0 {
            for i in [0, 2] {
                let two = codes.two.get(b);
                (v[i], v[i + 1]) = (two as u32 >> 4, two as u32 & 15);
                if two < 0 {
                    for v in &mut v[i..i + 2] {
                        *v = codes.one.get(b).max(0) as u32;
                        if *v == 100 {
                            *v += large(b);
                        }
                    }
                }
            }
        }
        for v in v {
            if v != 0 {
                to[at] = if b.bit() { v as f32 } else { -(v as f32) };
                zeros = 0;
            } else {
                zeros += 1;
                sparse |= zeros > len >> 8;
            }
            at += 1;
        }
    }
    let escape_bits = (len - 1).ilog2() + 1;
    while at < len {
        let code = codes.values[dense as usize].get(b);
        let v = match code {
            1 => break,
            0 => {
                let v = large(b) as f32;
                at += match b.unary(false, 3) {
                    0 => 0,
                    1 => b.read(2) as usize + 1,
                    2 => b.read(escape_bits) as usize + 4,
                    _ => return err("a number in a block"),
                };
                v
            }
            2.. => {
                let (run, level) = if dense { (DENSE_RUN[code as usize], DENSE_LEVEL[code as usize]) } else { (SPARSE_RUN[code as usize], SPARSE_LEVEL[code as usize]) };
                at += run as usize;
                level as f32
            }
            _ => return err("a code in a block"),
        };
        let v = if b.bit() { v } else { -v };
        // (one that is too far on is an error there, too)
        let Some(to) = to.get_mut(at) else { return err("too much in a block") };
        *to = v;
        at += 1;
    }
    Ok(())
}

/// From frequencies to sound: a cosine transform of the fourth kind, backwards.
struct Waves {
    n: usize,
    /// Turned before and after, with half of the loudness each.
    turns: Vec<(f32, f32)>,
    circle: Vec<(f32, f32)>,
}

impl Waves {
    fn new(n: usize, loud: f64) -> Waves {
        let at = |a: f64, by: f64| ((a.cos() * by) as f32, (a.sin() * by) as f32);
        Waves {
            n,
            turns: (0..n / 2).map(|i| at(-PI * (8 * i + 1) as f64 / (8 * n) as f64, loud.sqrt())).collect(),
            circle: (0..n / 4).map(|i| at(-4.0 * PI * i as f64 / n as f64, 1.0)).collect(),
        }
    }

    fn make(&self, from: &[f32], to: &mut [f32]) {
        let n = self.n;
        let half = n / 2;
        let times = |a: (f32, f32), b: (f32, f32)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
        let shift = usize::BITS - half.ilog2();
        let mut z = vec![(0.0, 0.0); half];
        for i in 0..half {
            z[i.reverse_bits() >> shift] = times((from[2 * i], from[n - 1 - 2 * i]), self.turns[i]);
        }
        let mut size = 2;
        while size <= half {
            let step = half / size;
            for part in z.chunks_exact_mut(size) {
                let (a, b) = part.split_at_mut(size / 2);
                for (i, (a, b)) in a.iter_mut().zip(b).enumerate() {
                    let t = times(*b, self.circle[i * step]);
                    *b = (a.0 - t.0, a.1 - t.1);
                    *a = (a.0 + t.0, a.1 + t.1);
                }
            }
            size *= 2;
        }
        for (i, z) in z.into_iter().enumerate() {
            let z = times(z, self.turns[i]);
            to[n - 1 - 2 * i] = z.0;
            to[2 * i] = -z.1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_are_cosines() {
        for n in [64, 128, 1024] {
            let from: Vec<f32> = (0..n).map(|i| ((i * i * 7919 + 13) % 2001) as f32 / 1000.0 - 1.0).collect();
            let mut to = vec![0.0; n];
            Waves::new(n, 0.25).make(&from, &mut to);
            for (i, &v) in to.iter().enumerate() {
                let angle = |j: usize| PI * ((2 * j + 1) * (2 * (n - 1 - i) + 1)) as f64 / (4 * n) as f64;
                let sum: f64 = from.iter().enumerate().map(|(j, &x)| x as f64 * angle(j).cos()).sum();
                assert!((v as f64 - sum * 0.25).abs() < 1e-3, "{n}, {i}: {v} for {}", sum * 0.25);
            }
        }
    }

    #[test]
    fn nonsense_is_no_harm() {
        let mut extra = [0; 18];
        (extra[0], extra[14]) = (16, 0xe0);
        let mut w = WmaPro::new(44100, 2, 1024, &extra).unwrap();
        let mut seed = 1u32;
        let mut pcm = Vec::new();
        for _ in 0..400 {
            let data: Vec<u8> = (0..1024)
                .map(|_| {
                    seed = seed.wrapping_mul(0x0019_660d).wrapping_add(0x3c6e_f35f);
                    (seed >> 24) as u8
                })
                .collect();
            let _ = w.decode(&data, &mut pcm);
            pcm.clear();
        }
    }
}
