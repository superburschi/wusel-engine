// SPDX-License-Identifier: GPL-3.0-or-later

//! AVI files: which bytes belong to the pictures and which to the sound.

use crate::{Error, Result};
use std::ops::Range;

fn err<T>(m: &str) -> Result<T> {
    Err(Error::Invalid(format!("AVI: {m}")))
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..)?.first_chunk().map(|b| u16::from_le_bytes(*b))
}

fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..)?.first_chunk().map(|b| u32::from_le_bytes(*b))
}

/// The film's picture track.
#[derive(Default)]
pub struct Pictures {
    pub kind: [u8; 4],
    pub width: usize,
    pub height: usize,
    /// Seconds of each.
    pub step: f64,
    pub parts: Vec<Range<usize>>,
}

#[derive(Default)]
pub struct Sounds {
    /// Number of the format: 1 samples as they are, 0x55 MP3.
    pub kind: u16,
    pub rate: u32,
    pub channels: usize,
    pub bits: u16,
    pub parts: Vec<Range<usize>>,
}

#[derive(Default)]
pub struct Avi {
    pub pictures: Pictures,
    pub sounds: Option<Sounds>,
}

enum Stream {
    Pictures,
    Sounds,
    Other,
}

impl Avi {
    pub fn parse(d: &[u8]) -> Result<Avi> {
        if d.len() < 12 || !d.starts_with(b"RIFF") || &d[8..12] != b"AVI " {
            return err("not such a file");
        }
        let mut avi = Avi::default();
        let mut streams = Vec::new();
        let mut at = 12;
        // (lists are gone into, so everything lies in one row)
        while let (Some(name), Some(len)) = (d.get(at..at + 4), u32_at(d, at + 4)) {
            let (from, len) = (at + 8, len as usize);
            let to = from.saturating_add(len).min(d.len());
            if name == b"LIST" || name == b"RIFF" {
                at = from + 4;
                continue;
            }
            let part = &d[from..to];
            match name {
                b"strh" => {
                    let kind = part.get(..4).unwrap_or(&[]);
                    let first = !streams.iter().any(|s| matches!((s, kind), (Stream::Pictures, b"vids") | (Stream::Sounds, b"auds")));
                    streams.push(match kind {
                        b"vids" if first => {
                            let (scale, rate) = (u32_at(part, 20).unwrap_or(0), u32_at(part, 24).unwrap_or(0));
                            avi.pictures.step = if scale == 0 || rate == 0 { 0.04 } else { scale as f64 / rate as f64 };
                            Stream::Pictures
                        }
                        b"auds" if first => {
                            avi.sounds = Some(Sounds::default());
                            Stream::Sounds
                        }
                        _ => Stream::Other,
                    });
                }
                b"strf" => match (streams.last(), &mut avi.sounds) {
                    (Some(Stream::Pictures), _) => {
                        let size = |o| u32_at(part, o).map_or(0, |v| (v as i32).unsigned_abs() as usize);
                        (avi.pictures.width, avi.pictures.height) = (size(4), size(8));
                        avi.pictures.kind = part.get(16..20).and_then(|k| k.try_into().ok()).unwrap_or_default();
                    }
                    (Some(Stream::Sounds), Some(s)) => {
                        let word = |o| u16_at(part, o).unwrap_or(0);
                        (s.kind, s.channels, s.bits) = (word(0), word(2) as usize, word(14));
                        s.rate = u32_at(part, 4).unwrap_or(0);
                    }
                    _ => {}
                },
                // `00dc`, `01wb`: number of the stream and what it is
                &[a @ b'0'..=b'9', b @ b'0'..=b'9', _, _] => match streams.get((a - b'0') as usize * 10 + (b - b'0') as usize) {
                    Some(Stream::Pictures) => avi.pictures.parts.push(from..to),
                    Some(Stream::Sounds) => avi.sounds.iter_mut().for_each(|s| s.parts.push(from..to)),
                    _ => {}
                },
                _ => {}
            }
            at = from.saturating_add(len).saturating_add(len & 1);
        }
        let (w, h) = (avi.pictures.width, avi.pictures.height);
        if w == 0 || h == 0 || w > 4096 || h > 4096 || avi.pictures.parts.is_empty() {
            return err("no pictures");
        }
        avi.sounds = avi.sounds.filter(|s| s.rate > 0 && (1..=2).contains(&s.channels));
        Ok(avi)
    }
}
