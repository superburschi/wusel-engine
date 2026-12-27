// SPDX-License-Identifier: GPL-3.0-or-later

//! The films of all games: [`Film`] opens a file of any of their kinds and gives one picture after
//! the other, with the sound that belongs to it.
//!
//! | Game | File | Picture and sound |
//! |---|---|---|
//! | IV | `.bik` | Bink ([`crate::bink`]) |
//! | II, Gold Edition | `.smk` | Smacker |
//! | II and III in English and French, History Edition | `.avi`, `.dat` | MPEG-4, MP3 |
//! | I and III in German, History Edition | `.wmv`, `.dat` | VC-1, Windows Media Audio 10 Professional |

mod asf;
mod avi;
mod bits;
mod mp3;
mod mpeg4;
mod picture;
mod smacker;
mod vc1;
mod wmapro;

use crate::bink::{self, Bink};
use crate::{Error, Result};
use std::ops::Range;
pub use smacker::Smacker;

/// What the sound of a film is like; its samples lie between -1 and 1, those of all channels
/// one after the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sound {
    pub rate: u32,
    pub channels: usize,
}

/// One picture: brightness and two colours (BT.601, 16 to 235 and 16 to 240), rows without gaps.
pub struct Picture {
    /// When it is shown, in seconds.
    pub time: f64,
    pub planes: [Vec<u8>; 3],
    /// Width and height of the second and third plane.
    pub colour: (usize, usize),
}

impl Picture {
    /// From a picture with 256 colours; nothing of it is lost but the last bit or two.
    fn from_colours(time: f64, w: usize, h: usize, pixels: &[u8], palette: &[[u8; 3]; 256]) -> Picture {
        let yuv = palette.map(|[r, g, b]| {
            let (r, g, b) = (r as f32, g as f32, b as f32);
            let y = 0.299 * r + 0.587 * g + 0.114 * b;
            let (u, v) = ((b - y) / 1.772, (r - y) / 1.402);
            [y * 219.0 / 255.0 + 16.5, u * 224.0 / 255.0 + 128.5, v * 224.0 / 255.0 + 128.5].map(|v| v as u8)
        });
        let plane = |i: usize| pixels.iter().map(|&p| yuv[p as usize][i]).collect();
        Picture { time, planes: [plane(0), plane(1), plane(2)], colour: (w, h) }
    }
}

enum Kind {
    Bink { file: Bink, video: Box<bink::VideoDecoder>, sound: Option<bink::AudioDecoder>, index: usize },
    Smacker(Box<Smacker>),
    Parts(Box<Parts>),
}

/// A file in which each picture and each piece of sound has its own place.
struct Parts {
    data: Vec<u8>,
    /// Seconds and places.
    pictures: Vec<(f64, Vec<Range<usize>>)>,
    index: usize,
    video: Video,
    audio: Audio,
    /// Samples of each channel so far.
    heard: usize,
    /// Of one part.
    bytes: Vec<u8>,
    size: (usize, usize),
}

enum Video {
    /// `true`: the first picture is there already.
    Mpeg4(mpeg4::Mpeg4, bool),
    Vc1(vc1::Vc1),
}

enum Audio {
    None,
    Mp3(mp3::Mp3),
    WmaPro { decoder: Box<wmapro::WmaPro>, parts: std::vec::IntoIter<Vec<Range<usize>>> },
}

impl Parts {
    /// The sound up to a time.
    fn hear(&mut self, sound: Sound, until: f64, pcm: &mut Vec<f32>) {
        let before = pcm.len();
        let heard = self.heard;
        let far = |pcm: &Vec<f32>| (heard + (pcm.len() - before) / sound.channels) as f64 > until * sound.rate as f64;
        while !far(pcm) {
            match &mut self.audio {
                Audio::Mp3(mp3) => {
                    if !mp3.more(sound.channels, pcm) {
                        break;
                    }
                }
                Audio::WmaPro { decoder, parts } if parts.len() > 0 => {
                    join(&self.data, &parts.next().unwrap(), &mut self.bytes);
                    if let Err(e) = decoder.decode(&self.bytes, pcm) {
                        log::debug!("{e}");
                    }
                }
                _ => break,
            }
        }
        self.heard += (pcm.len() - before) / sound.channels;
    }

    fn picture(time: f64, planes: &picture::Planes, (w, h): (usize, usize)) -> Picture {
        let colour = (w.div_ceil(2), h.div_ceil(2));
        Picture { time, planes: [planes[0].cut(w, h), planes[1].cut(colour.0, colour.1), planes[2].cut(colour.0, colour.1)], colour }
    }

    fn next(&mut self) -> Option<Picture> {
        let size = self.size;
        let mut shown = None;
        while shown.is_none() {
            let Some((time, places)) = self.pictures.get(self.index) else {
                if let Video::Vc1(v) = &mut self.video {
                    v.last(&mut |time, planes| shown = Some(Self::picture(time, planes, size)));
                }
                break;
            };
            self.index += 1;
            join(&self.data, places, &mut self.bytes);
            // (what is broken is left out: the film goes on with the next picture)
            let good = match &mut self.video {
                Video::Mpeg4(v, there) => {
                    let good = if std::mem::take(there) { Ok(()) } else { v.decode(&self.bytes) };
                    shown = (v.width, v.height).eq(&size).then(|| Self::picture(*time, v.planes(), size));
                    good
                }
                Video::Vc1(v) => v.decode(&self.bytes, *time, &mut |time, planes| shown = Some(Self::picture(time, planes, size))),
            };
            if let Err(e) = good {
                log::debug!("{e}");
            }
        }
        shown
    }
}

fn join(data: &[u8], places: &[Range<usize>], to: &mut Vec<u8>) {
    to.clear();
    places.iter().for_each(|r| to.extend_from_slice(&data[r.clone()]));
}

/// The size in which pixels of another shape are shown.
fn shape((w, h): (usize, usize), (x, y): (u32, u32)) -> (usize, usize) {
    let (x, y) = (x.max(1) as usize, y.max(1) as usize);
    if x >= y { (w * x / y, h) } else { (w, h * y / x) }
}

/// Sound comes this much earlier than the pictures (seconds): it must never wait for them.
const AHEAD: f64 = 0.4;

pub struct Film {
    /// Of the pictures.
    pub width: usize,
    pub height: usize,
    /// The shape in which they are shown.
    pub shape: (usize, usize),
    /// In seconds.
    pub length: f64,
    pub sound: Option<Sound>,
    kind: Kind,
}

impl Film {
    pub fn open(data: Vec<u8>) -> Result<Film> {
        if data.starts_with(b"BIK") {
            let file = Bink::parse(data)?;
            let video = Box::new(bink::VideoDecoder::new(&file)?);
            let decoder = file.audio.first().and_then(|t| bink::AudioDecoder::new(t).ok());
            let sound = decoder.as_ref().map(|a| Sound { rate: a.sample_rate(), channels: a.channels() });
            let (width, height) = (file.width as usize, file.height as usize);
            let length = file.frame_count() as f64 / file.fps();
            return Ok(Film { width, height, shape: (width, height), length, sound, kind: Kind::Bink { file, video, sound: decoder, index: 0 } });
        }
        if data.starts_with(b"SMK") {
            let f = Smacker::parse(data)?;
            let (width, height) = (f.width, f.height);
            let shape = (width, if f.tall { 2 * height } else { height });
            return Ok(Film { width, height, shape, length: f.frames() as f64 * f.step, sound: f.sound(), kind: Kind::Smacker(Box::new(f)) });
        }
        if data.starts_with(b"RIFF") {
            let file = avi::Avi::parse(&data)?;
            let p = file.pictures;
            if !matches!(&p.kind.map(|c| c.to_ascii_uppercase()), b"FMP4" | b"MP4V" | b"XVID" | b"DIVX" | b"DX50") {
                return unknown("pictures", &p.kind);
            }
            let length = p.parts.len() as f64 * p.step;
            // (an empty one means that the last one stays)
            let mut pictures = Vec::new();
            for (i, r) in p.parts.into_iter().enumerate().filter(|(_, r)| !r.is_empty()) {
                pictures.push((i as f64 * p.step, vec![r]));
            }
            let mut video = mpeg4::Mpeg4::new(p.width, p.height);
            // (the shape of a pixel is in the first picture's header)
            let Some(first) = pictures.first() else { return unknown("pictures", b"none") };
            video.decode(&data[first.1[0].clone()])?;
            let size = (video.width, video.height);
            let shape = shape(size, video.pixel);
            let (mut audio, mut sound) = (Audio::None, None);
            if let Some(s) = file.sounds.filter(|s| s.kind == 0x55) {
                match mp3::Mp3::new(s.parts.iter().flat_map(|r| &data[r.clone()]).copied().collect()) {
                    Ok(mp3) => (audio, sound) = (Audio::Mp3(mp3), Some(Sound { rate: s.rate, channels: s.channels })),
                    Err(e) => log::warn!("a film without its sound: {e}"),
                }
            }
            let parts = Parts { data, pictures, index: 0, video: Video::Mpeg4(video, true), audio, heard: 0, bytes: Vec::new(), size };
            return Ok(Film { width: size.0, height: size.1, shape, length, sound, kind: Kind::Parts(Box::new(parts)) });
        }
        if data.starts_with(&asf::HEADER) {
            let file = asf::Asf::parse(&data)?;
            let p = file.pictures;
            if &p.kind.map(|c| c.to_ascii_uppercase()) != b"WVC1" {
                return unknown("pictures", &p.kind);
            }
            let video = vc1::Vc1::new(&p.extra)?;
            let size = (video.whole.width, video.whole.height);
            let shape = shape(size, video.whole.pixel);
            let step = p.parts.len().checked_sub(2).map_or(0.0, |n| (p.parts[n].time - p.parts[0].time) / n.max(1) as f64);
            let length = p.parts.iter().fold(0.0, |l: f64, p| l.max(p.time)) + step;
            let pictures = p.parts.into_iter().map(|p| (p.time, p.places)).collect();
            let (mut audio, mut sound) = (Audio::None, None);
            if let Some(s) = file.sound.filter(|s| s.kind[..2] == [0x62, 0x01]) {
                match wmapro::WmaPro::new(s.rate, s.channels, s.block, &s.extra) {
                    Ok(decoder) => {
                        let parts = s.parts.into_iter().map(|p| p.places).collect::<Vec<_>>().into_iter();
                        audio = Audio::WmaPro { decoder: Box::new(decoder), parts };
                        sound = Some(Sound { rate: s.rate, channels: s.channels });
                    }
                    Err(e) => log::warn!("a film without its sound: {e}"),
                }
            }
            let parts = Parts { data, pictures, index: 0, video: Video::Vc1(video), audio, heard: 0, bytes: Vec::new(), size };
            return Ok(Film { width: size.0, height: size.1, shape, length, sound, kind: Kind::Parts(Box::new(parts)) });
        }
        Err(Error::Invalid("a film of a kind nobody knows".into()))
    }

    /// The next picture, `None` after the last one. The sound that is heard from about then on is
    /// put at the end of `pcm`: the whole film's sound without gaps, from its beginning.
    pub fn next(&mut self, pcm: &mut Vec<f32>) -> Result<Option<Picture>> {
        match &mut self.kind {
            Kind::Bink { file, video, sound, index } => {
                if *index >= file.frame_count() {
                    return Ok(None);
                }
                let packet = file.packet(*index)?;
                if let (Some(a), Some(data)) = (sound, packet.audio.first()) {
                    a.decode(data, pcm)?;
                }
                let f = video.decode(packet.video)?;
                let time = *index as f64 / file.fps();
                *index += 1;
                Ok(Some(Picture { time, planes: [0, 1, 2].map(|p| f.plane(p).to_vec()), colour: (self.width / 2, self.height / 2) }))
            }
            Kind::Smacker(f) => f.next(pcm),
            Kind::Parts(f) => {
                let picture = f.next();
                if let Some(sound) = self.sound {
                    // (after the last picture all that is left)
                    f.hear(sound, picture.as_ref().map_or(f64::MAX, |p| p.time + AHEAD), pcm);
                }
                Ok(picture)
            }
        }
    }
}

fn unknown<T>(what: &str, kind: &[u8]) -> Result<T> {
    Err(Error::Invalid(format!("a film with {what} of the kind {:?}", String::from_utf8_lossy(kind))))
}
