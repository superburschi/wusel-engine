// SPDX-License-Identifier: GPL-3.0-or-later

//! The wrapping around nearly every file of the game: scrambled and packed, each under
//! its own name. The key is not in here: [`Key::find`] works it out from the player's files.

use std::borrow::Cow;

use crate::{Error, Result, u32_at};

const MARK: [u8; 8] = *b"\x12\x18\x09\x06rc00";
const HEADER: usize = 20;
/// No file of the game is near this.
const LARGEST: usize = 256 << 20;

/// Is this file wrapped? The others are plain.
pub fn is_wrapped(file: &[u8]) -> bool {
    file.starts_with(&MARK)
}

/// The key all files of an installation share.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Key([u8; 16]);

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(…)")
    }
}

struct Header {
    sum: u32,
    key_sum: u32,
    size: usize,
}

impl Header {
    fn read(file: &[u8]) -> Option<Header> {
        if !is_wrapped(file) || file.len() < HEADER {
            return None;
        }
        Some(Header {
            sum: u32_at(file, 8)?,
            key_sum: u32_at(file, 12)?,
            size: u32_at(file, 16)? as usize,
        })
    }
}

/// The random numbers of the wrapping.
struct Random(u32);

impl Random {
    fn new(seed: u32) -> Random {
        const BITS: [u32; 8] = [12, 23, 10, 25, 8, 27, 6, 29];
        let mut state = seed & 0x7FFF_FFFF;
        let set = state.count_ones() as usize;
        if set < 8 {
            BITS[..8 - set].iter().for_each(|bit| state |= 1 << bit);
        } else if set > 24 {
            BITS[..set - 24].iter().for_each(|bit| state &= !(1 << bit));
        }
        Random(state.max(1))
    }

    fn next(&mut self) -> u32 {
        self.0 = (u64::from(self.0) * 16807 % 0x7FFF_FFFF) as u32;
        self.0
    }

    fn bytes(&mut self, count: usize) -> Vec<u8> {
        (0..count).map(|_| self.next() as u8).collect()
    }
}

/// The second pass of the scrambling, the only one that needs the key: few places far apart.
struct Second {
    bytes: Vec<u8>,
    first: usize,
    step: usize,
}

/// Undoes the first pass and tells the second.
fn first_pass(body: &mut [u8], key_sum: u32) -> Second {
    let mut random = Random::new(key_sum);
    let count = (random.next() & 0x7F) as usize + 0x80;
    let bytes = random.bytes(count);
    for (byte, x) in body.iter_mut().zip(bytes.iter().cycle()) {
        *byte ^= x;
    }
    let count = (random.next() & 0x0F) as usize + 0x11;
    let bytes = random.bytes(count);
    let first = random.next() as usize % body.len().max(1);
    let step = (random.next() & 0x1FFF) as usize + 0x2000;
    Second { bytes, first, step }
}

/// Unpacks a body. Ends with the input or when more than `size` bytes came out.
fn unpack(body: &[u8], size: usize) -> Vec<u8> {
    const RING: usize = 1024;
    let mut ring = [0x20u8; RING];
    let mut cursor = 0x3F0;
    let mut out = Vec::with_capacity(size.min(LARGEST));
    let mut put = |out: &mut Vec<u8>, ring: &mut [u8; RING], byte: u8| {
        out.push(byte);
        ring[cursor] = byte;
        cursor = (cursor + 1) % RING;
    };
    let mut input = body.iter().copied();
    while let Some(flags) = input.next() {
        for bit in 0..8 {
            if out.len() > size {
                return out;
            }
            let Some(a) = input.next() else { return out };
            if flags >> bit & 1 == 1 {
                put(&mut out, &mut ring, a);
                continue;
            }
            let Some(b) = input.next() else { return out };
            let from = usize::from(a) + (usize::from(b & 0xF0) << 4);
            for i in 0..usize::from(b & 0x0F) + 3 {
                let byte = ring[(from + i) % RING];
                put(&mut out, &mut ring, byte);
            }
        }
    }
    out
}

fn base_name(name: &str) -> String {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    name.to_ascii_lowercase()
}

/// Maps and saved games are under the shared key itself: players rename them.
fn may_be_renamed(name: &str) -> bool {
    name.ends_with(".s2m") || name.ends_with(".sav")
}

/// What a file's name does to the key.
fn name_bytes(name: &str) -> [u8; 16] {
    let name = base_name(name);
    let mut bytes = [0; 16];
    if !may_be_renamed(&name) {
        // One byte a letter, as Windows has it in Western Europe (`help_gebäude.dds`)
        let letters: Vec<u8> = name.chars().map(|c| u8::try_from(c).unwrap_or(b'?')).collect();
        let mut random = Random::new(crc32fast::hash(&letters));
        bytes.iter_mut().for_each(|byte| *byte = random.next() as u8);
    }
    bytes
}

impl Key {
    /// The contents of `file`, which must have come with `name` (a path will do). Plain files stay as they are.
    pub fn unwrap<'a>(&self, name: &str, file: &'a [u8]) -> Result<Cow<'a, [u8]>> {
        if !is_wrapped(file) {
            return Ok(Cow::Borrowed(file));
        }
        let header = Header::read(file).ok_or(Error::Damaged("wrapping too short"))?;
        let mut key = name_bytes(name);
        key.iter_mut().zip(self.0).for_each(|(a, b)| *a ^= b);
        if crc32fast::hash(&key) != header.key_sum {
            return Err(Error::Damaged("wrapped under another name or key"));
        }
        let mut body = file[HEADER..].to_vec();
        let second = first_pass(&mut body, header.key_sum);
        for place in (second.first..body.len()).step_by(second.step) {
            let x = usize::from(key[place % 16]) ^ place;
            body[place] ^= second.bytes[x % second.bytes.len()];
        }
        let out = unpack(&body, header.size);
        if out.len() != header.size || crc32fast::hash(&out) != header.sum {
            return Err(Error::Damaged("wrong sum of the contents"));
        }
        Ok(Cow::Owned(out))
    }

    /// Finds the key from any files of the installation, given as name and contents: about fifty
    /// small ones (under 8 KB) and a map (`.s2m`), which proves the result. Stops as soon as it is sure.
    ///
    /// In a small file the key touches a single byte of the body. The sum in the header tells which
    /// values of that byte are right, and so which values one byte of the key can have; every file
    /// leaves fewer.
    pub fn find<N: AsRef<str>, F: AsRef<[u8]>>(
        files: impl IntoIterator<Item = (N, F)>,
    ) -> Result<Key> {
        let mut possible = [[true; 256]; 16];
        let mut proof = None;
        for (name, file) in files {
            let (name, file) = (base_name(name.as_ref()), file.as_ref());
            let Some(header) = Header::read(file) else { continue };
            if may_be_renamed(&name) {
                proof = Some(header.key_sum);
            }
            narrow(&mut possible, &name, &file[HEADER..], &header);
            if let Some(key) = proof.and_then(|sum| settled(&possible, sum)) {
                return Ok(key);
            }
        }
        Err(Error::NoKey)
    }
}

fn narrow(possible: &mut [[bool; 256]; 16], name: &str, body: &[u8], header: &Header) {
    let mut body = body.to_vec();
    let second = first_pass(&mut body, header.key_sum);
    let place = second.first;
    if place + second.step < body.len() || body.is_empty() {
        return;
    }
    let scrambled = body[place];
    let right: Vec<bool> = (second.bytes.iter())
        .map(|x| {
            body[place] = scrambled ^ x;
            let out = unpack(&body, header.size);
            out.len() == header.size && crc32fast::hash(&out) == header.sum
        })
        .collect();
    // A file damaged or renamed by the player says nothing
    if !right.contains(&true) {
        return;
    }
    let by_name = name_bytes(name)[place % 16];
    for (value, possible) in possible[place % 16].iter_mut().enumerate() {
        let x = value ^ usize::from(by_name) ^ place;
        *possible &= right[x % right.len()];
    }
}

/// The key, once few enough are left to try them all.
fn settled(possible: &[[bool; 256]; 16], sum: u32) -> Option<Key> {
    let left: Vec<Vec<u8>> = (possible.iter())
        .map(|p| (0..=255u8).filter(|&v| p[usize::from(v)]).collect())
        .collect();
    let ways = left.iter().try_fold(1usize, |ways, l| ways.checked_mul(l.len()))?;
    if ways > 1 << 16 {
        return None;
    }
    (0..ways).find_map(|mut way| {
        let mut key = [0; 16];
        for (byte, left) in key.iter_mut().zip(&left) {
            *byte = left[way % left.len()];
            way /= left.len();
        }
        (crc32fast::hash(&key) == sum).then_some(Key(key))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wraps like the game does, only without packing anything.
    fn wrap(key: [u8; 16], name: &str, contents: &[u8]) -> Vec<u8> {
        let mut own = name_bytes(name);
        own.iter_mut().zip(key).for_each(|(a, b)| *a ^= b);
        let mut body = Vec::new();
        for eight in contents.chunks(8) {
            body.push(0xFF);
            body.extend_from_slice(eight);
        }
        let key_sum = crc32fast::hash(&own);
        let second = first_pass(&mut body, key_sum);
        for place in (second.first..body.len()).step_by(second.step) {
            let x = usize::from(own[place % 16]) ^ place;
            body[place] ^= second.bytes[x % second.bytes.len()];
        }
        let mut file = MARK.to_vec();
        for number in [crc32fast::hash(contents), key_sum, contents.len() as u32] {
            file.extend_from_slice(&number.to_le_bytes());
        }
        file.extend(body);
        file
    }

    const OWN: [u8; 16] = *b"not a game's key";

    #[test]
    fn unwraps() {
        let text: Vec<u8> = (0..30_000u32).map(|i| (i * i >> 7) as u8).collect();
        let file = wrap(OWN, "text.lua", &text);
        let key = Key(OWN);
        assert_eq!(*key.unwrap("Scripts/TEXT.lua", &file).unwrap(), *text);
        assert!(key.unwrap("other.lua", &file).is_err());
        assert_eq!(*key.unwrap("other.lua", b"plain").unwrap(), *b"plain");
        assert!(key.unwrap("text.lua", &file[..19]).is_err());
    }

    #[test]
    fn copies_from_the_ring() {
        // One byte as it is, then three bytes from it on, over the writing place
        assert_eq!(unpack(&[1, b'a', 0xF0, 0x30], 4), b"aaaa");
        // The ring begins full of spaces
        assert_eq!(unpack(&[0, 0, 0], 3), b"   ");
    }

    #[test]
    fn finds_the_key() {
        let files = (0..400u32).map(|i| {
            let name = format!("file{i}.txt");
            let contents = format!("contents of number {i} {}", i * 7919);
            let file = wrap(OWN, &name, contents.as_bytes());
            (name, file)
        });
        let map = [("a.s2m".to_string(), wrap(OWN, "a.s2m", b"map"))];
        assert!(Key::find(map.clone().into_iter().chain(files.clone())).unwrap() == Key(OWN));
        assert!(Key::find(files).is_err());
        assert!(Key::find(map).is_err());
    }
}
