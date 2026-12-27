// SPDX-License-Identifier: GPL-3.0-or-later
//
// How the packets are read follows FFmpeg 6.1.1, https://ffmpeg.org, libavformat/asfdec_f.c:
// Copyright (c) 2000, 2001 Fabrice Bellard. Published there under the GNU Lesser General Public
// License, version 2.1 or later, which allows the use under this project's licence.

//! ASF files (`.wmv`): which bytes belong to the pictures and which to the sound, and when.

use crate::{Error, Result};
use std::ops::Range;

fn err<T>(m: &str) -> Result<T> {
    Err(Error::Invalid(format!("ASF: {m}")))
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..)?.first_chunk().map(|b| u16::from_le_bytes(*b))
}

fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..)?.first_chunk().map(|b| u32::from_le_bytes(*b))
}

pub const HEADER: [u8; 16] = [0x30, 0x26, 0xb2, 0x75, 0x8e, 0x66, 0xcf, 0x11, 0xa6, 0xd9, 0, 0xaa, 0, 0x62, 0xce, 0x6c];

// (the first part of the long names is enough for the others)
const FILE: u32 = 0x8cab_dca1;
const STREAM: u32 = 0xb7dc_0791;
const EXTENSION: u32 = 0x5fbf_03b5;
const STREAM_MORE: u32 = 0x14e6_a5cb;
const DATA: u32 = 0x75b2_2636;
const SOUND: u32 = 0xf869_9e40;
const PICTURES: u32 = 0xbc19_efc0;

/// One picture or one piece of sound, in one or several places of the file.
pub struct Part {
    /// Seconds.
    pub time: f64,
    pub places: Vec<Range<usize>>,
    size: usize,
}

#[derive(Default)]
pub struct Stream {
    number: u8,
    /// Of the format: letters of the pictures, a number for the sound.
    pub kind: [u8; 4],
    pub width: usize,
    pub height: usize,
    pub rate: u32,
    pub channels: usize,
    /// Bytes of a packet of sound.
    pub block: usize,
    /// What the decoder has to know.
    pub extra: Vec<u8>,
    pub parts: Vec<Part>,
}

#[derive(Default)]
pub struct Asf {
    pub pictures: Stream,
    pub sound: Option<Stream>,
    /// Bytes of a packet, milliseconds all times are too late.
    packet: usize,
    early: u64,
}

impl Asf {
    pub fn parse(d: &[u8]) -> Result<Asf> {
        if !d.starts_with(&HEADER) || d.len() < 30 {
            return err("not such a file");
        }
        let mut asf = Asf::default();
        let end = u32_at(d, 16).map_or(0, |n| n as usize).min(d.len());
        asf.objects(&d[..end], 30);
        let p = &asf.pictures;
        if asf.packet == 0 || p.number == 0 || p.width == 0 || p.height == 0 || p.width > 4096 || p.height > 4096 {
            return err("no pictures");
        }
        let mut at = end;
        while let (Some(name), Some(size)) = (u32_at(d, at), u32_at(d, at + 16)) {
            if name == DATA {
                let mut from = at + 50;
                while from < d.len() {
                    // (a broken packet: the next one begins at its place all the same)
                    let _ = asf.packet(d, from);
                    from += asf.packet;
                }
                break;
            }
            at = at.saturating_add((size as usize).max(24));
        }
        for s in [Some(&mut asf.pictures), asf.sound.as_mut()].into_iter().flatten() {
            s.parts.retain(|p| p.size == p.places.iter().map(|r| r.len()).sum::<usize>() && p.size > 0);
        }
        if asf.pictures.parts.is_empty() {
            return err("no pictures");
        }
        asf.sound = asf.sound.filter(|s| s.rate > 0 && !s.parts.is_empty());
        Ok(asf)
    }

    fn objects(&mut self, d: &[u8], mut at: usize) {
        while let (Some(name), Some(size)) = (u32_at(d, at), u32_at(d, at + 16)) {
            let to = at.saturating_add((size as usize).max(24));
            let body = d.get(at + 24..to.min(d.len())).unwrap_or(&[]);
            match name {
                FILE => {
                    self.early = u32_at(body, 56).unwrap_or(0) as u64;
                    self.packet = u32_at(body, 72).filter(|&n| (64..1 << 24).contains(&n)).unwrap_or(0) as usize;
                }
                STREAM => {
                    self.stream(body);
                }
                EXTENSION => self.objects(body, 22),
                STREAM_MORE => {
                    // names and further data, then perhaps the stream itself
                    let word = |o| u16_at(body, o).unwrap_or(0) as usize;
                    let mut o = 64;
                    for _ in 0..word(60) {
                        o += 4 + word(o + 2);
                    }
                    for _ in 0..word(62) {
                        o += 22 + u32_at(body, o + 18).unwrap_or(0) as usize;
                    }
                    self.objects(body, o);
                }
                _ => {}
            }
            at = to;
        }
    }

    fn stream(&mut self, d: &[u8]) -> Option<()> {
        let number = d.get(48)? & 0x7f;
        let own = &d[54.min(d.len())..];
        match u32_at(d, 0)? {
            PICTURES if self.pictures.number == 0 => {
                let format = own.get(11..)?;
                let extra = (u32_at(format, 0)? as usize).min(format.len());
                self.pictures = Stream {
                    number,
                    kind: format.get(16..20)?.try_into().ok()?,
                    width: u32_at(format, 4)? as usize,
                    height: u32_at(format, 8)? as usize,
                    extra: format.get(40..extra).unwrap_or(&[]).to_vec(),
                    ..Default::default()
                };
            }
            SOUND if self.sound.is_none() => {
                let extra = u16_at(own, 16).unwrap_or(0) as usize;
                self.sound = Some(Stream {
                    number,
                    kind: [own[0], own[1], 0, 0],
                    channels: u16_at(own, 2)? as usize,
                    rate: u32_at(own, 4)?,
                    block: u16_at(own, 12)? as usize,
                    extra: own.get(18..18 + extra)?.to_vec(),
                    ..Default::default()
                });
            }
            _ => {}
        }
        Some(())
    }

    fn packet(&mut self, d: &[u8], from: usize) -> Option<()> {
        let end = from.checked_add(self.packet)?.min(d.len());
        let mut at = from;
        let byte = |at: &mut usize| {
            *at += 1;
            (*at <= end).then(|| d[*at - 1])
        };
        // a number of 0, 1, 2 or 4 bytes
        let number = |at: &mut usize, kind: u8| -> Option<usize> {
            let n = [0, 1, 2, 4][kind as usize & 3];
            let v = d.get(*at..*at + n)?.iter().rev().fold(0, |v, &b| v << 8 | b as usize);
            *at += n;
            (*at <= end).then_some(v)
        };
        let mut flags = byte(&mut at)?;
        if flags & 0x80 != 0 {
            at += (flags & 15) as usize;
            flags = byte(&mut at)?;
        }
        let kinds = byte(&mut at)?;
        number(&mut at, flags >> 5)?;
        number(&mut at, flags >> 1)?;
        let empty = number(&mut at, flags >> 3)?;
        at += 6;
        let several = flags & 1 != 0;
        let (count, long) = if several { byte(&mut at).map(|v| (v & 63, v >> 6))? } else { (1, 0) };
        let end = end.checked_sub(empty)?;
        for _ in 0..count {
            let stream = byte(&mut at)? & 0x7f;
            number(&mut at, kinds >> 4)?;
            let offset = number(&mut at, kinds >> 2)?;
            let more = number(&mut at, kinds)?;
            let (size, time) = (u32_at(d, at).unwrap_or(0) as usize, u32_at(d, at + 4).unwrap_or(0));
            let step = d.get(at).copied().unwrap_or(0);
            at += more;
            let len = if several { number(&mut at, long)? } else { end.checked_sub(at)? };
            let to = at.checked_add(len).filter(|&to| to <= end)?;
            let early = self.early as f64;
            let streams = [Some(&mut self.pictures), self.sound.as_mut()];
            if let Some(s) = streams.into_iter().flatten().find(|s| s.number == stream) {
                let seconds = |ms: usize| (ms as f64 - early) / 1000.0;
                if more == 1 {
                    // several small ones, whole
                    let mut time = offset;
                    while at < to {
                        let n = d[at] as usize;
                        let place = at + 1..at + 1 + n;
                        if place.end > to {
                            break;
                        }
                        at = place.end;
                        s.parts.push(Part { time: seconds(time), places: vec![place], size: n });
                        time += step as usize;
                    }
                } else if more >= 8 {
                    if offset == 0 {
                        s.parts.push(Part { time: seconds(time as usize), places: vec![at..to], size });
                    } else if let Some(p) = s.parts.last_mut().filter(|p| p.places.iter().map(|r| r.len()).sum::<usize>() == offset && offset + len <= p.size) {
                        p.places.push(at..to);
                    }
                }
            }
            at = to;
        }
        Some(())
    }
}
