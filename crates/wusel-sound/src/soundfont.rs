// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads SoundFonts: instruments made of recordings. Both kinds, SF2 (16 bit) and SF3
//! (each recording is an Ogg Vorbis file). Written after the published description
//! "SoundFont Technical Specification 2.04"; the numbers of generators are from there.
//!
//! Only the lists are kept in memory; recordings are read when a piece needs them, and
//! forgotten when nobody plays them any more.

use crate::{Error, Result, decode};
use std::collections::HashMap;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

/// The bank of the drums.
pub const DRUM_BANK: u16 = 128;
/// Nobody makes lists as long as this.
const LONGEST_LIST: u32 = 64 << 20;
/// Frames of one recording.
const LONGEST_SAMPLE: u32 = 1 << 26;
/// Regions of all instruments together.
const MOST_REGIONS: usize = 200_000;

/// Numbers of the generators that are used.
pub mod generator {
    pub const START: usize = 0;
    pub const END: usize = 1;
    pub const LOOP_START: usize = 2;
    pub const LOOP_END: usize = 3;
    pub const START_COARSE: usize = 4;
    pub const MOD_LFO_TO_PITCH: usize = 5;
    pub const VIB_LFO_TO_PITCH: usize = 6;
    pub const MOD_ENV_TO_PITCH: usize = 7;
    pub const FILTER: usize = 8;
    pub const RESONANCE: usize = 9;
    pub const MOD_LFO_TO_FILTER: usize = 10;
    pub const MOD_ENV_TO_FILTER: usize = 11;
    pub const END_COARSE: usize = 12;
    pub const MOD_LFO_TO_VOLUME: usize = 13;
    pub const CHORUS: usize = 15;
    pub const REVERB: usize = 16;
    pub const PAN: usize = 17;
    pub const MOD_LFO_DELAY: usize = 21;
    pub const MOD_LFO_FREQ: usize = 22;
    pub const VIB_LFO_DELAY: usize = 23;
    pub const VIB_LFO_FREQ: usize = 24;
    /// Delay, attack, hold, decay, sustain, release and two for the key.
    pub const MOD_ENV: usize = 25;
    pub const VOL_ENV: usize = 33;
    pub const INSTRUMENT: usize = 41;
    pub const KEYS: usize = 43;
    pub const VELOCITIES: usize = 44;
    pub const LOOP_START_COARSE: usize = 45;
    pub const KEY: usize = 46;
    pub const VELOCITY: usize = 47;
    pub const ATTENUATION: usize = 48;
    pub const LOOP_END_COARSE: usize = 50;
    pub const COARSE_TUNE: usize = 51;
    pub const FINE_TUNE: usize = 52;
    pub const SAMPLE: usize = 53;
    pub const MODE: usize = 54;
    pub const SCALE: usize = 56;
    pub const CLASS: usize = 57;
    pub const ROOT: usize = 58;
    pub const COUNT: usize = 61;
}
use generator as g;

/// What an instrument begins with.
fn defaults() -> [i32; g::COUNT] {
    let mut v = [0; g::COUNT];
    v[g::FILTER] = 13500;
    for i in [g::MOD_LFO_DELAY, g::VIB_LFO_DELAY] {
        v[i] = -12000;
    }
    for env in [g::MOD_ENV, g::VOL_ENV] {
        for i in [0, 1, 2, 3, 5] {
            v[env + i] = -12000;
        }
    }
    v[g::KEYS] = 0x7F00;
    v[g::VELOCITIES] = 0x7F00;
    (v[g::KEY], v[g::VELOCITY], v[g::ROOT], v[g::SCALE]) = (-1, -1, -1, 100);
    v
}

/// Changes a generator by what is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Modulator {
    source: u16,
    pub to: u16,
    amount: i16,
    by: u16,
    transform: u16,
}

/// The harder a key is struck, the louder. (The other modulators everything has are those of
/// the channel; the one that makes soft notes duller is left out, as others do, since
/// its description changed and fonts are made without it.)
const LOUDER: Modulator =
    Modulator { source: 0x0502, to: g::ATTENUATION as u16, amount: 960, by: 0, transform: 0 };

impl Modulator {
    fn is_like(&self, o: &Self) -> bool {
        (self.source, self.to, self.by, self.transform) == (o.source, o.to, o.by, o.transform)
    }

    /// Volume, position, expression and effects belong to the channel.
    fn is_of_channel(&self) -> bool {
        [self.source, self.by].iter().any(|s| s & 0x80 != 0 && matches!(s & 127, 7 | 10 | 11 | 91 | 93))
    }

    /// What it adds when a note begins.
    pub fn value(&self, key: u8, velocity: u8) -> f32 {
        let v = self.amount as f32 * source(self.source, key, velocity);
        let v = if self.by == 0 { v } else { v * source(self.by, key, velocity) };
        if self.transform == 2 { v.abs() } else { v }
    }
}

/// 0 to 1, or -1 to 1.
fn source(what: u16, key: u8, velocity: u8) -> f32 {
    let x = match (what & 0x80 != 0, what & 127) {
        (false, 0) => return 1.0,
        (false, 2) => velocity,
        (false, 3) => key,
        // wheels and controllers rest at 0
        _ => 0,
    };
    let x = x as f32 / 127.0;
    let x = if what & 0x100 != 0 { 1.0 - x } else { x };
    let curve = |x: f32| match what >> 10 {
        1 => (-40.0 / 96.0 * (1.0 - x).max(1e-6).log10()).clamp(0.0, 1.0),
        2 => (1.0 + 40.0 / 96.0 * x.max(1e-6).log10()).clamp(0.0, 1.0),
        3 => (x >= 0.5) as u8 as f32,
        _ => x,
    };
    if what & 0x200 == 0 {
        return curve(x);
    }
    match what >> 10 {
        1 | 2 => curve((2.0 * x - 1.0).abs()).copysign(2.0 * x - 1.0),
        _ => 2.0 * curve(x) - 1.0,
    }
}

/// A recording and how it is played for some keys and velocities.
#[derive(Debug, Clone)]
pub struct Region {
    pub values: [i32; g::COUNT],
    pub modulators: Vec<Modulator>,
    pub sample: u16,
    keys: [u8; 2],
    velocities: [u8; 2],
}

impl Region {
    #[cfg(test)]
    fn plays(&self, key: u8, velocity: u8) -> bool {
        outside(self.keys, key) == 0 && outside(self.velocities, velocity) == 0
    }
}

/// How far a key is outside of a range.
fn outside(range: [u8; 2], key: u8) -> u8 {
    range[0].saturating_sub(key).max(key.saturating_sub(range[1]))
}

#[derive(Debug, Clone)]
pub struct Preset {
    pub bank: u16,
    pub program: u16,
    pub name: String,
    pub regions: Vec<Region>,
}

impl Preset {
    /// What is heard of a key. If it is outside of all, the nearest one: the built-in
    /// instruments have only the keys that the games' pieces use.
    pub fn plays(&self, key: u8, velocity: u8) -> impl Iterator<Item = &Region> {
        let far = move |r: &Region| {
            outside(r.keys, key) as u32 * 2 + (outside(r.velocities, velocity) > 0) as u32
        };
        let nearest = self.regions.iter().map(far).min().unwrap_or(0);
        // a drum that is not there is silent
        let most = if self.bank == DRUM_BANK { 0 } else { nearest };
        self.regions.iter().filter(move |r| far(r) <= most)
    }
}

#[derive(Debug, Clone, Copy)]
struct Header {
    start: u32,
    end: u32,
    repeat: [u32; 2],
    rate: u32,
    root: u8,
    correction: i8,
    packed: bool,
}

/// A recording, ready to be played.
#[derive(Debug, PartialEq)]
pub struct Sample {
    pub data: Vec<i16>,
    pub rate: f32,
    /// First frame of the part that repeats, and the one after it.
    pub repeat: [u32; 2],
    pub root: u8,
    /// Cents.
    pub correction: i8,
}

/// Where the font is.
#[derive(Debug, Clone)]
enum Place {
    File(PathBuf),
    Built(&'static [u8]),
}

trait Source: Read + Seek {}
impl<T: Read + Seek> Source for T {}

impl Place {
    fn open(&self) -> Result<Box<dyn Source>> {
        Ok(match self {
            Self::File(p) => Box::new(std::io::BufReader::new(std::fs::File::open(p).map_err(|e| crate::io(p, e))?)),
            Self::Built(b) => Box::new(Cursor::new(*b)),
        })
    }
}

#[derive(Debug)]
pub struct Font {
    place: Place,
    pub name: String,
    pub presets: Vec<Preset>,
    headers: Vec<Header>,
    /// Where the recordings begin, and their length in bytes.
    data: (u64, u64),
    loaded: Mutex<HashMap<u16, Weak<Sample>>>,
}

fn bad(what: &str) -> Error {
    Error::Invalid(format!("SoundFont: {what}"))
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn text(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).trim().to_owned()
}

/// Where the lists of the file are.
#[derive(Default)]
struct Lists {
    name: String,
    data: (u64, u64),
    lists: HashMap<[u8; 4], Vec<u8>>,
}

fn lists(from: &mut dyn Source) -> Result<Lists> {
    let damaged = |_| bad("cut off");
    let mut head = [0; 12];
    from.read_exact(&mut head).map_err(damaged)?;
    if &head[..4] != b"RIFF" || &head[8..] != b"sfbk" {
        return Err(bad("another kind of file"));
    }
    let all = from.seek(SeekFrom::End(0)).map_err(damaged)?;
    let mut out = Lists::default();
    let mut at = 12;
    let mut looked = 0;
    while at + 8 <= all {
        looked += 1;
        if looked > 1000 {
            return Err(bad("too many parts"));
        }
        from.seek(SeekFrom::Start(at)).map_err(damaged)?;
        let mut head = [0; 8];
        from.read_exact(&mut head).map_err(damaged)?;
        let (id, len) = ([head[0], head[1], head[2], head[3]], u32_at(&head, 4));
        if &id == b"LIST" {
            // (what is in a list stands behind its name)
            at += 12;
            continue;
        }
        let inside = at + 8;
        if inside + len as u64 > all {
            return Err(bad("cut off"));
        }
        match &id {
            b"smpl" => out.data = (inside, len as u64),
            b"INAM" | b"phdr" | b"pbag" | b"pmod" | b"pgen" | b"inst" | b"ibag" | b"imod" | b"igen" | b"shdr" => {
                if len > LONGEST_LIST {
                    return Err(bad("too long"));
                }
                let mut body = vec![0; len as usize];
                from.read_exact(&mut body).map_err(damaged)?;
                if &id == b"INAM" { out.name = text(&body) } else { _ = out.lists.insert(id, body) }
            }
            _ => {}
        }
        at = inside + len as u64 + (len & 1) as u64;
    }
    Ok(out)
}

/// The generators and modulators of a zone.
#[derive(Clone, Default)]
struct Zone {
    values: Vec<(usize, i32)>,
    modulators: Vec<Modulator>,
}

impl Zone {
    fn get(&self, what: usize) -> Option<i32> {
        self.values.iter().rev().find(|v| v.0 == what).map(|v| v.1)
    }

    /// This one after the one that counts for all.
    fn over(&self, all: &Zone) -> Zone {
        let mut out = all.clone();
        out.values.extend(&self.values);
        replace(&mut out.modulators, &self.modulators);
        out
    }
}

/// Later ones take the place of those like them.
fn replace(list: &mut Vec<Modulator>, new: &[Modulator]) {
    for m in new {
        match list.iter_mut().find(|o| o.is_like(m)) {
            Some(o) => *o = *m,
            None => list.push(*m),
        }
    }
}

/// The zones of presets (`p`) or instruments (`i`).
struct Zones<'a> {
    bags: &'a [u8],
    generators: &'a [u8],
    modulators: &'a [u8],
}

impl Zones<'_> {
    fn one(&self, n: usize) -> Result<Zone> {
        let bag = |n: usize| self.bags.get(4 * n..4 * n + 4).ok_or_else(|| bad("a zone is missing"));
        let (from, to) = (bag(n)?, bag(n + 1)?);
        let part = |list: &'_ [u8], size: usize, at: usize| -> Result<Vec<u8>> {
            let (a, b) = (u16_at(from, at) as usize * size, u16_at(to, at) as usize * size);
            list.get(a..b).map(<[u8]>::to_vec).ok_or_else(|| bad("a zone is broken"))
        };
        let value = |b: &[u8]| {
            let what = u16_at(b, 0) as usize;
            let raw = u16_at(b, 2);
            // two bytes or a number of something, else a value with a sign
            let is_plain = matches!(what, g::KEYS | g::VELOCITIES | g::INSTRUMENT | g::SAMPLE | g::MODE);
            (what, if is_plain { raw as i32 } else { raw as i16 as i32 })
        };
        let values = part(self.generators, 4, 0)?.chunks_exact(4).map(value).filter(|v| v.0 < g::COUNT).collect();
        let modulator = |b: &[u8]| Modulator {
            source: u16_at(b, 0),
            to: u16_at(b, 2),
            amount: u16_at(b, 4) as i16,
            by: u16_at(b, 6),
            transform: u16_at(b, 8),
        };
        let mut modulators = Vec::new();
        let all: Vec<Modulator> = part(self.modulators, 10, 2)?.chunks_exact(10).map(modulator).collect();
        // (one that changes another one is not understood)
        replace(&mut modulators, &all.into_iter().filter(|m| (m.to as usize) < g::COUNT && !m.is_of_channel()).collect::<Vec<_>>());
        Ok(Zone { values, modulators })
    }

    /// The zones from `from` to `to`, each with what the first one says for all.
    fn all(&self, from: usize, to: usize, target: usize) -> Result<Vec<Zone>> {
        let mut common = Zone::default();
        let mut out = Vec::new();
        for n in from..to {
            let zone = self.one(n)?;
            if zone.get(target).is_some() {
                out.push(zone.over(&common));
            } else if n == from {
                common = zone;
            }
        }
        Ok(out)
    }
}

/// Both ends of a range that is in both.
fn common(a: i32, b: i32) -> Option<[u8; 2]> {
    let (low, high) = ((a & 255).max(b & 255), (a >> 8 & 255).min(b >> 8 & 255));
    (low <= high).then_some([low as u8, high.min(127) as u8])
}

impl Font {
    pub fn open(path: &Path) -> Result<Self> {
        Self::read(Place::File(path.to_owned()))
    }

    /// One that is part of the program.
    pub fn built(data: &'static [u8]) -> Result<Self> {
        Self::read(Place::Built(data))
    }

    fn read(place: Place) -> Result<Self> {
        let Lists { name, data, lists } = lists(&mut *place.open()?)?;
        let list = |id: &[u8; 4]| lists.get(id).map(Vec::as_slice).ok_or_else(|| bad("a list is missing"));
        let headers: Vec<Header> = list(b"shdr")?
            .chunks_exact(46)
            .map(|b| Header {
                start: u32_at(b, 20),
                end: u32_at(b, 24),
                repeat: [u32_at(b, 28), u32_at(b, 32)],
                rate: u32_at(b, 36),
                root: b[40],
                correction: b[41] as i8,
                packed: u16_at(b, 44) & 0x10 != 0,
            })
            .collect();
        let of = |bags, generators, modulators| -> Result<Zones> {
            Ok(Zones { bags: list(bags)?, generators: list(generators)?, modulators: list(modulators)? })
        };
        let instruments = of(b"ibag", b"igen", b"imod")?;
        let inst: Vec<usize> = list(b"inst")?.chunks_exact(22).map(|b| u16_at(b, 20) as usize).collect();
        // (the last one of each list only says where the one before it ends)
        let known = headers.len().saturating_sub(1);
        let mut parts: Vec<Vec<Zone>> = Vec::new();
        for ends in inst.windows(2) {
            let mut zones = instruments.all(ends[0], ends[1], g::SAMPLE)?;
            zones.retain(|z| z.get(g::SAMPLE).is_some_and(|s| (s as usize) < known));
            parts.push(zones);
        }
        let zones = of(b"pbag", b"pgen", b"pmod")?;
        let heads: Vec<&[u8]> = list(b"phdr")?.chunks_exact(38).collect();
        let mut presets = Vec::new();
        let mut count = 0;
        for two in heads.windows(2) {
            let mut regions = Vec::new();
            let bag = |b: &[u8]| u16_at(b, 24) as usize;
            for outer in zones.all(bag(two[0]), bag(two[1]), g::INSTRUMENT)? {
                let number = outer.get(g::INSTRUMENT).unwrap_or(0) as usize;
                let inner = parts.get(number).ok_or_else(|| bad("an instrument is missing"))?;
                regions.extend(inner.iter().filter_map(|i| region(&outer, i)));
                count += inner.len();
                if count > MOST_REGIONS {
                    return Err(bad("too many instruments"));
                }
            }
            let (program, bank) = (u16_at(two[0], 20), u16_at(two[0], 22));
            presets.push(Preset { bank, program, name: text(&two[0][..20]), regions });
        }
        presets.retain(|p| !p.regions.is_empty());
        if presets.is_empty() || data.1 == 0 {
            return Err(bad("nothing in it"));
        }
        Ok(Self { place, name, presets, headers, data, loaded: Mutex::default() })
    }

    /// The instrument with this number; if it is not there, a relative.
    pub fn preset(&self, bank: u16, program: u8) -> Option<&Preset> {
        let program = program as u16;
        let of = |bank| self.presets.iter().filter(move |p| p.bank == bank);
        if bank == DRUM_BANK {
            return of(bank).find(|p| p.program == program).or_else(|| of(bank).next());
        }
        let exact = of(bank).chain(of(0)).find(|p| p.program == program);
        // General MIDI has families of eight
        exact.or_else(|| of(0).min_by_key(|p| (p.program / 8 != program / 8, p.program.abs_diff(program))))
    }

    /// Reads a recording, or finds it if somebody plays it already.
    pub fn sample(&self, number: u16) -> Result<Arc<Sample>> {
        let known = || self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(s) = known().get(&number).and_then(Weak::upgrade) {
            return Ok(s);
        }
        let new = Arc::new(self.load(number)?);
        let mut all = known();
        all.retain(|_, s| s.strong_count() > 0);
        all.insert(number, Arc::downgrade(&new));
        Ok(new)
    }

    fn load(&self, number: u16) -> Result<Sample> {
        let h = *self.headers.get(number as usize).ok_or_else(|| bad("a recording is missing"))?;
        // bytes, or frames of two bytes
        let size = if h.packed { 1 } else { 2 };
        let (from, to) = (h.start as u64 * size, h.end as u64 * size);
        if from >= to || to > self.data.1 || (to - from) / size > LONGEST_SAMPLE as u64 {
            return Err(bad("a recording is broken"));
        }
        let mut bytes = vec![0; (to - from) as usize];
        let mut source = self.place.open()?;
        let read = source.seek(SeekFrom::Start(self.data.0 + from)).and_then(|_| source.read_exact(&mut bytes));
        read.map_err(|_| bad("cut off"))?;
        let (data, repeat) = if h.packed {
            let s = decode::ogg(bytes)?;
            let mono = s.data.chunks_exact(2).map(|f| (f[0] * 32767.0).round() as i16);
            (mono.collect::<Vec<_>>(), h.repeat)
        } else {
            let all = bytes.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]));
            (all.collect(), h.repeat.map(|r| r.saturating_sub(h.start)))
        };
        if data.is_empty() {
            return Err(bad("an empty recording"));
        }
        let rate = h.rate.clamp(400, 192_000) as f32;
        let root = if h.root > 127 { 60 } else { h.root };
        Ok(Sample { data, rate, repeat, root, correction: h.correction })
    }
}

/// An instrument's zone as a preset plays it; none if no key has both.
fn region(outer: &Zone, inner: &Zone) -> Option<Region> {
    let range = |what| common(outer.get(what).unwrap_or(0x7F00), inner.get(what).unwrap_or(0x7F00));
    let (keys, velocities) = (range(g::KEYS)?, range(g::VELOCITIES)?);
    let mut values = defaults();
    inner.values.iter().for_each(|&(what, v)| values[what] = v);
    let own = [
        g::START, g::END, g::LOOP_START, g::LOOP_END, g::START_COARSE, g::END_COARSE, g::INSTRUMENT, g::KEYS, g::VELOCITIES, g::LOOP_START_COARSE,
        g::KEY, g::VELOCITY, g::LOOP_END_COARSE, g::SAMPLE, g::MODE, g::CLASS, g::ROOT,
    ];
    for (what, value) in values.iter_mut().enumerate().filter(|(what, _)| !own.contains(what)) {
        *value += outer.get(what).unwrap_or(0);
    }
    let mut modulators = vec![LOUDER];
    replace(&mut modulators, &inner.modulators);
    // (those of the preset are added to them)
    modulators.extend(&outer.modulators);
    modulators.retain(|m| m.amount != 0);
    Some(Region { sample: values[g::SAMPLE] as u16, values, modulators, keys, velocities })
}

impl PartialEq for Font {
    fn eq(&self, other: &Self) -> bool {
        match (&self.place, &other.place) {
            (Place::File(a), Place::File(b)) => a == b,
            (Place::Built(a), Place::Built(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

/// The instruments that are part of the program: what the pieces of Settlers I and II need of
/// MuseScore General (`instruments/make.py`).
pub fn built_in() -> Option<Arc<Font>> {
    static FONT: OnceLock<Option<Arc<Font>>> = OnceLock::new();
    let read = || match Font::built(include_bytes!("../instruments/general.sf3")) {
        Ok(f) => Some(Arc::new(f)),
        Err(e) => {
            log::error!("the instruments of the program: {e}");
            None
        }
    };
    FONT.get_or_init(read).clone()
}

/// Fonts that a program uses, read when they are needed.
static ADDED: Mutex<Vec<(PathBuf, Weak<Font>)>> = Mutex::new(Vec::new());

/// A font of the player's, by its number for [`crate::music::Instruments`]; the same file has
/// the same number.
pub fn add(path: &Path) -> u32 {
    let mut all = ADDED.lock().unwrap_or_else(PoisonError::into_inner);
    let known = all.iter().position(|f| f.0 == path);
    known.unwrap_or_else(|| {
        all.push((path.to_owned(), Weak::new()));
        all.len() - 1
    }) as u32
}

/// The font with this number, if it can be read.
pub fn added(number: u32) -> Option<Arc<Font>> {
    let mut all = ADDED.lock().unwrap_or_else(PoisonError::into_inner);
    let (path, font) = all.get_mut(number as usize)?;
    if let Some(f) = font.upgrade() {
        return Some(f);
    }
    match Font::open(path) {
        Ok(f) => {
            let f = Arc::new(f);
            *font = Arc::downgrade(&f);
            Some(f)
        }
        Err(e) => {
            log::warn!("{}: {e}", path.display());
            None
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A second of 440 Hz at 32000 Hz; the part of [`made`] that repeats has whole waves.
    pub fn sine() -> Vec<i16> {
        let step = std::f32::consts::TAU * 440.0 / 32000.0;
        (0..32000).map(|i| ((i as f32 * step).sin() * 16000.0) as i16).collect()
    }

    /// A font with one instrument, which has these generators.
    pub fn made(sample: &[i16], generators: &[(usize, i32)]) -> Vec<u8> {
        let shorts = |v: &[i32]| v.iter().flat_map(|&x| (x as u16).to_le_bytes()).collect::<Vec<u8>>();
        let chunk = |id: &[u8], body: Vec<u8>| {
            let mut out = [id, &(body.len() as u32).to_le_bytes()].concat();
            out.extend(&body);
            out.resize(out.len().next_multiple_of(2), 0);
            out
        };
        let named = |name: &str, rest: Vec<u8>| {
            let mut out = name.as_bytes().to_vec();
            out.resize(20, 0);
            out.extend(rest);
            out
        };
        let preset = |name, bag| named(name, [shorts(&[0, 0, bag]), vec![0; 12]].concat());
        let own = generators.len() as i32 + 1;
        let mut list: Vec<i32> = generators.iter().flat_map(|&(a, b)| [a as i32, b]).collect();
        list.extend([g::SAMPLE as i32, 0, 0, 0]);
        let mut head = Vec::new();
        // 440 Hz have 800 frames for 11 waves
        for n in [0, sample.len() as u32, 8000, 16000, 32000] {
            head.extend(n.to_le_bytes());
        }
        head.extend([69, 0, 0, 0, 1, 0]);
        let lists = [
            chunk(b"phdr", [preset("Tone", 0), preset("EOP", 1)].concat()),
            chunk(b"pbag", shorts(&[0, 0, 1, 0])),
            chunk(b"pmod", vec![0; 10]),
            chunk(b"pgen", shorts(&[g::INSTRUMENT as i32, 0, 0, 0])),
            chunk(b"inst", [named("Tone", shorts(&[0])), named("EOI", shorts(&[1]))].concat()),
            chunk(b"ibag", shorts(&[0, 0, own, 0])),
            chunk(b"imod", vec![0; 10]),
            chunk(b"igen", shorts(&list)),
            chunk(b"shdr", [named("sine", head), vec![0; 46]].concat()),
        ];
        let sound = sample.iter().flat_map(|x| x.to_le_bytes()).collect();
        let body = [
            b"sfbk".to_vec(),
            chunk(b"LIST", [b"INFO".to_vec(), chunk(b"INAM", b"made up\0".to_vec())].concat()),
            chunk(b"LIST", [b"sdta".to_vec(), chunk(b"smpl", sound)].concat()),
            chunk(b"LIST", [b"pdta".to_vec(), lists.concat()].concat()),
        ];
        chunk(b"RIFF", body.concat())
    }

    fn read(bytes: &[u8]) -> Result<Font> {
        Font::built(Box::leak(bytes.to_vec().into_boxed_slice()))
    }

    #[test]
    fn reads_what_is_there() {
        let f = read(&made(&sine(), &[(g::KEYS, 0x5028), (g::PAN, -250)])).unwrap();
        assert_eq!((f.name.as_str(), f.presets.len()), ("made up", 1));
        let r = &f.presets[0].regions[0];
        assert_eq!((r.values[g::PAN], r.values[g::FILTER], r.sample), (-250, 13500, 0));
        assert!(r.plays(0x28, 1) && r.plays(0x50, 127) && !r.plays(0x51, 100));
        assert_eq!(r.modulators, [LOUDER]);
        assert!([0, 0x30, 127].iter().all(|&k| f.presets[0].plays(k, 9).count() == 1));
        let s = f.sample(0).unwrap();
        assert_eq!((s.data.len(), s.rate, s.repeat, s.root), (32000, 32000.0, [8000, 16000], 69));
        // whoever plays it too gets the same one
        assert!(Arc::ptr_eq(&s, &f.sample(0).unwrap()));
        assert!(f.sample(1).is_err() && f.sample(900).is_err());
        // no other instrument: this one, also for the drums if there were any
        assert!(f.preset(0, 77).is_some() && f.preset(DRUM_BANK, 0).is_none());
    }

    #[test]
    fn damage() {
        let good = made(&sine()[..400], &[(g::MODE, 1)]);
        assert!(read(&good).is_ok());
        let play = |bytes: &[u8]| {
            let Ok(f) = read(bytes) else { return };
            for p in &f.presets {
                p.regions.iter().for_each(|r| _ = f.sample(r.sample));
            }
        };
        for n in (0..good.len()).step_by(3) {
            play(&good[..n]);
        }
        // (all of the lists; not the recording)
        let lists = good.len() - 460;
        for n in (0..100).chain(lists..good.len()) {
            for v in [0, 1, 0x7F, 0xFF] {
                let mut bad = good.clone();
                bad[n] = v;
                play(&bad);
            }
        }
        assert!(read(b"RIFF").is_err() && read(&[]).is_err());
    }

    #[test]
    fn the_built_in_one_is_whole() {
        let f = built_in().unwrap();
        assert_eq!(f.presets.len(), 35);
        let regions = || f.presets.iter().flat_map(|p| &p.regions);
        let mut numbers: Vec<u16> = regions().map(|r| r.sample).collect();
        numbers.sort();
        numbers.dedup();
        assert_eq!(numbers.len(), f.headers.len() - 1);
        for n in numbers {
            let s = f.sample(n).unwrap();
            assert!(s.data.iter().any(|x| x.abs() > 500), "{n} is silent");
            let repeats = regions().any(|r| r.sample == n && r.values[g::MODE] & 1 == 1);
            assert!(!repeats || s.repeat[1] as usize <= s.data.len(), "{n}: {:?} of {}", s.repeat, s.data.len());
        }
    }

    #[test]
    fn curves() {
        let m = |source, amount| Modulator { source, to: 8, amount, by: 0, transform: 0 };
        // straight, turned round, both ways
        assert_eq!(m(0x0002, 127).value(60, 100).round(), 100.0);
        assert_eq!(m(0x0102, 127).value(60, 100).round(), 27.0);
        assert!(m(0x0203, 100).value(127, 1) > 99.0 && m(0x0203, 100).value(0, 1) < -99.0);
        assert_eq!(m(0x0C02, 5).value(0, 63), 0.0);
        assert_eq!(m(0x0C02, 5).value(0, 64), 5.0);
        // half as hard is 12 dB
        assert!((LOUDER.value(60, 64) - 119.0).abs() < 2.0 && LOUDER.value(60, 127) == 0.0);
    }
}
