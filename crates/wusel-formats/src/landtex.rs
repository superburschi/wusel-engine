//! Landscape texture pages (`2.gh6`, `41.gh6`, …) and the rules that map
//! map ground types onto them.

use crate::{Error, Result, read_file, reader::Reader};
use std::path::Path;

pub const PAGES: usize = 44;

/// Decoded texture pages, RGBA8, `size`×`size` each.
pub struct LandTextures {
    pub size: u32,
    pub pages: Vec<Vec<u8>>,
}

impl LandTextures {
    /// Load the direct-colour record of a landscape file (`set` 2 or 41).
    pub fn open(gfx_dir: &Path, set: u32, high: bool) -> Result<Self> {
        let ext = if high { "gh6" } else { "gl6" };
        let data = read_file(&gfx_dir.join(format!("{set}.{ext}")))?;
        let want_kind = if high { 1 } else { 0 };
        let size: u32 = if high { 256 } else { 128 };
        let mut off = crate::gfx::HEADER;
        loop {
            let mut r = Reader::at(&data, off);
            let kind = r.u16()?;
            let _sub = r.u8()?;
            let _count = r.u8()?;
            let len = r.u32()? as usize;
            let payload = off + 8;
            let end = if len == 0 { data.len() } else { payload + len };
            if kind == want_kind {
                let page_bytes = (size * size * 2) as usize;
                if end - payload < page_bytes * PAGES {
                    return Err(Error::Invalid("landscape record too small".into()));
                }
                let pages = (0..PAGES)
                    .map(|p| {
                        let src = &data[payload + p * page_bytes..payload + (p + 1) * page_bytes];
                        src.chunks_exact(2)
                            .flat_map(|b| {
                                crate::gfx::decode_color(
                                    u16::from_le_bytes([b[0], b[1]]),
                                    crate::gfx::PixelFormat::Rgb565,
                                )
                            })
                            .collect()
                    })
                    .collect();
                return Ok(Self { size, pages });
            }
            if len == 0 || end >= data.len() {
                return Err(Error::Invalid(format!(
                    "no record of kind {want_kind} in {set}.{ext}"
                )));
            }
            off = end;
        }
    }
}

/// The sets of ground: of most maps, with snow on the mountains, and of "The New World" (the second
/// mission CD and the one after it), with lava.
pub const FIRST_SET: u32 = 2;
pub const NEW_WORLD: u32 = 41;

/// The seamless pages of bare rock and of what lies on top of it, and the one with the borders
/// between them.
const ROCK: usize = 8;
const TOPS: usize = 17;
const ON_ROCK: usize = 16;

impl LandTextures {
    /// The ground of "The New World" with snow in the place of the lava, put together from both sets:
    /// the snow is that of the first one, and the rock between it gets the colours of the other's.
    pub fn new_world_with_snow(gfx_dir: &Path, high: bool) -> Result<Self> {
        let mut new = Self::open(gfx_dir, NEW_WORLD, high)?;
        let old = Self::open(gfx_dir, FIRST_SET, high)?;
        new.take_snow(&old);
        Ok(new)
    }

    /// The same for whoever has read both: this is the new world's, and `from` the first set.
    pub fn take_snow(&mut self, from: &Self) {
        let (there, here) = (spread(&from.pages[ROCK]), spread(&self.pages[ROCK]));
        self.pages[TOPS] = from.pages[TOPS].clone();
        let mut page = from.pages[ON_ROCK].clone();
        for p in page.chunks_exact_mut(4) {
            let [r, g, b] = [0, 1, 2].map(|c| f32::from(p[c]));
            // snow is bluish and bright, the rock of that set brown
            let bright = (3.0 * r + 6.0 * g + b) / 10.0;
            let snow = ((b - r + 15.0) / 30.0).clamp(0.0, 1.0) * ((bright - 50.0) / 50.0).clamp(0.0, 1.0);
            for (c, was) in [r, g, b].into_iter().enumerate() {
                let rock = here[c].0 + (was - there[c].0) * here[c].1 / there[c].1.max(1.0);
                p[c] = (rock * (1.0 - snow) + was * snow).clamp(0.0, 255.0) as u8;
            }
        }
        self.pages[ON_ROCK] = page;
    }
}

/// Of red, green and blue of a page: how much there is on average, and how far it goes from that.
fn spread(page: &[u8]) -> [(f32, f32); 3] {
    let n = (page.len() / 4).max(1) as f64;
    [0, 1, 2].map(|c| {
        let all = || page.iter().skip(c).step_by(4).map(|&v| f64::from(v));
        let mean = all().sum::<f64>() / n;
        let far = all().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
        (mean as f32, far.sqrt() as f32)
    })
}

/// Page with a seamless 8×8-vertex tile for a ground type, if any.
pub fn big_tile_page(t: u8) -> Option<u8> {
    Some(match t {
        16 => 0,
        18 => 1,
        24 => 2,
        250 => 3,
        7 => 4,
        48 => 7,
        32 => 8,
        64 => 10,
        144 => 13,
        80 => 15,
        128 => 17,
        28 => 20,
        29 => 21,
        0..=6 | 17 | 20 | 21 | 23 | 25 | 33 | 35 | 65 | 81 | 96..=99 | 129 | 145 => return None,
        _ => 0,
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Transition {
    pub page: u8,
    pub cell_x: u8,
    pub cell_y: u8,
    /// On odd x, use the variant in the next cell row.
    pub alt_row: bool,
}

/// (pair type, single type, page, cell x, cell y, alt row)
const TRANSITIONS: &[(u8, u8, u8, u8, u8, bool)] = &[
    (25, 16, 3, 0, 0, true),
    (16, 25, 3, 1, 0, true),
    (48, 16, 3, 2, 0, true),
    (16, 48, 3, 3, 0, true),
    (25, 24, 3, 0, 2, true),
    (24, 25, 3, 1, 2, true),
    (18, 16, 3, 2, 2, true),
    (16, 18, 3, 3, 2, true),
    (0, 0, 5, 0, 0, false),
    (0, 99, 5, 0, 0, false),
    (96, 96, 5, 0, 0, false),
    (96, 97, 5, 0, 0, false),
    (96, 98, 5, 0, 0, false),
    (96, 99, 5, 0, 0, false),
    (97, 96, 5, 0, 0, false),
    (97, 97, 5, 0, 0, false),
    (97, 98, 5, 0, 0, false),
    (97, 99, 5, 0, 0, false),
    (98, 96, 5, 0, 0, false),
    (98, 97, 5, 0, 0, false),
    (98, 98, 5, 0, 0, false),
    (98, 99, 5, 0, 0, false),
    (99, 0, 5, 0, 0, false),
    (99, 96, 5, 0, 0, false),
    (99, 97, 5, 0, 0, false),
    (99, 98, 5, 0, 0, false),
    (99, 99, 5, 0, 0, false),
    (1, 1, 5, 1, 0, false),
    (2, 2, 5, 2, 0, false),
    (3, 3, 5, 3, 0, false),
    (4, 4, 5, 0, 1, false),
    (5, 5, 5, 1, 1, false),
    (6, 6, 5, 2, 1, false),
    (48, 0, 5, 0, 2, true),
    (0, 48, 5, 1, 2, true),
    (7, 5, 5, 2, 2, false),
    (7, 4, 5, 2, 3, false),
    (0, 1, 6, 0, 0, false),
    (1, 2, 6, 1, 0, false),
    (2, 3, 6, 2, 0, false),
    (3, 4, 6, 3, 0, false),
    (1, 0, 6, 0, 1, false),
    (2, 1, 6, 1, 1, false),
    (3, 2, 6, 2, 1, false),
    (4, 3, 6, 3, 1, false),
    (4, 5, 6, 0, 2, false),
    (5, 6, 6, 1, 2, false),
    (6, 7, 6, 2, 2, false),
    (5, 4, 6, 0, 3, false),
    (6, 5, 6, 1, 3, false),
    (7, 6, 6, 2, 3, false),
    (17, 17, 9, 0, 0, false),
    (33, 33, 9, 1, 0, false),
    (16, 17, 9, 2, 0, true),
    (17, 16, 9, 3, 0, true),
    (25, 25, 9, 0, 1, false),
    (17, 33, 9, 0, 2, true),
    (33, 17, 9, 1, 2, true),
    (33, 32, 9, 2, 2, true),
    (32, 33, 9, 3, 2, true),
    (20, 20, 11, 0, 0, false),
    (65, 65, 11, 1, 0, false),
    (65, 64, 11, 2, 0, true),
    (64, 65, 11, 3, 0, true),
    (20, 65, 11, 0, 2, true),
    (65, 20, 11, 1, 2, true),
    (16, 20, 11, 2, 2, true),
    (20, 16, 11, 3, 2, true),
    (23, 23, 12, 0, 0, false),
    (145, 145, 12, 1, 0, false),
    (145, 144, 12, 2, 0, true),
    (144, 145, 12, 3, 0, true),
    (23, 145, 12, 0, 2, true),
    (145, 23, 12, 1, 2, true),
    (16, 23, 12, 2, 2, true),
    (23, 16, 12, 3, 2, true),
    (21, 21, 14, 0, 0, false),
    (81, 81, 14, 1, 0, false),
    (16, 21, 14, 2, 0, true),
    (21, 16, 14, 3, 0, true),
    (21, 81, 14, 0, 2, true),
    (81, 21, 14, 1, 2, true),
    (81, 80, 14, 2, 2, true),
    (80, 81, 14, 3, 2, true),
    (35, 35, 16, 0, 0, false),
    (129, 129, 16, 1, 0, false),
    (32, 35, 16, 2, 0, true),
    (35, 32, 16, 3, 0, true),
    (35, 129, 16, 0, 2, true),
    (129, 35, 16, 1, 2, true),
    (129, 128, 16, 2, 2, true),
    (128, 129, 16, 3, 2, true),
    (16, 96, 18, 0, 0, true),
    (16, 97, 18, 1, 0, true),
    (16, 98, 18, 2, 0, true),
    (16, 0, 18, 3, 0, true),
    (16, 99, 18, 3, 0, true),
    (96, 16, 18, 0, 2, true),
    (97, 16, 18, 1, 2, true),
    (98, 16, 18, 2, 2, true),
    (0, 16, 18, 3, 2, true),
    (99, 16, 18, 3, 2, true),
    (28, 16, 19, 0, 0, true),
    (16, 28, 19, 1, 0, true),
    (29, 16, 19, 2, 0, true),
    (16, 29, 19, 3, 0, true),
];

/// Texture for a triangle where two vertices have type `pair` and one `single`.
pub fn transition(pair: u8, single: u8) -> Option<Transition> {
    TRANSITIONS
        .iter()
        .find(|e| e.0 == pair && e.1 == single)
        .map(|e| Transition {
            page: e.2,
            cell_x: e.3,
            cell_y: e.4,
            alt_row: e.5,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two pixels a page: a darker and a lighter one.
    fn set(rock: [[u8; 4]; 2], other: u8) -> LandTextures {
        let mut pages = vec![vec![other; 8]; PAGES];
        pages[ROCK] = rock.concat();
        LandTextures { size: 1, pages }
    }

    #[test]
    fn snow_lies_on_the_rock_of_the_new_world() {
        let brown = [[80, 70, 40, 255], [160, 150, 100, 255]];
        let green = [[70, 80, 60, 255], [150, 170, 130, 255]];
        let mut old = set(brown, 1);
        let snow = [200, 220, 250, 255];
        old.pages[TOPS] = snow.repeat(2);
        old.pages[ON_ROCK] = [snow, brown[0]].concat();
        let mut new = set(green, 2);
        new.take_snow(&old);
        assert_eq!(new.pages[TOPS], old.pages[TOPS]);
        assert_eq!(new.pages[ON_ROCK][..4], snow, "snow stays as it is");
        let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
        assert!(new.pages[ON_ROCK][4..].iter().zip(green[0]).all(|(a, b)| near(*a, b)), "{:?}", &new.pages[ON_ROCK]);
        // everything else is the new world's
        assert_eq!(new.pages[ROCK], green.concat());
        assert!((0..PAGES).filter(|n| ![ROCK, TOPS, ON_ROCK].contains(n)).all(|n| new.pages[n] == [2; 8]));
    }
}
