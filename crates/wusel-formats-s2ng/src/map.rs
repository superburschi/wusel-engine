// SPDX-License-Identifier: GPL-3.0-or-later

//! Maps (`maps/**/*.s2m`): how high the land is, what covers it, and what grows and lies on it.
//!
//! Fields are the nodes of a triangular grid; y counts from the south, and every odd row lies
//! half a field further east. The heights have a grid of the same kind, four times as fine.

use std::collections::HashMap;

use crate::{Error, Result, u32_at};

/// Steps of the fine grid from field to field.
pub const FINE: u32 = 4;
/// Units of the models from field to field, and for one step of a height.
pub const FIELD: f32 = 6.0;
pub const STEP: f32 = 0.001;
/// Ground lower than this is under water, whose surface is here.
pub const WATER: i32 = -100;

/// A tree or a stone that can be worked on, on its field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deposit {
    pub kind: u32,
    pub field: [u32; 2],
    /// Where exactly, on the fine grid
    pub fine: [u32; 2],
    /// 1 is grown up
    pub size: f32,
}

/// Something that only looks nice, or a rock in the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Doodad {
    pub kind: u32,
    pub fine: [u32; 2],
    pub blocks: bool,
}

pub struct Map {
    pub name: String,
    /// In fields
    pub width: u32,
    pub height: u32,
    /// Where the players begin
    pub starts: Vec<[u32; 2]>,
    /// For every point of the fine grid, `4 * width + 1` in a row, from the south
    pub heights: Vec<i32>,
    /// For every field the kind of its ground
    pub patterns: Vec<u32>,
    pub deposits: Vec<Deposit>,
    pub doodads: Vec<Doodad>,
}

/// The checksum of zlib, by which every part of a map tells its name.
fn checksum(name: &str) -> u32 {
    !name.bytes().fold(!0u32, |sum, byte| {
        (0..8).fold(sum ^ u32::from(byte), |sum, _| (sum >> 1) ^ (0xedb8_8320 & (sum & 1).wrapping_neg()))
    })
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn u32(&mut self) -> Result<u32> {
        let number = u32_at(self.data, self.at).ok_or(Error::Damaged("a map ends too early"))?;
        self.at += 4;
        Ok(number)
    }

    fn skip(&mut self, numbers: usize) -> Result<()> {
        self.at = numbers
            .checked_mul(4)
            .and_then(|bytes| self.at.checked_add(bytes))
            .filter(|end| *end <= self.data.len())
            .ok_or(Error::Damaged("a map ends too early"))?;
        Ok(())
    }

    /// A list's length, no more than can still follow with `each` bytes for one.
    fn count(&mut self, each: usize) -> Result<usize> {
        let count = self.u32()? as usize;
        let most = (self.data.len() - self.at) / each;
        if count <= most { Ok(count) } else { Err(Error::Damaged("a map's list is too long")) }
    }

    /// The head of a part; tells its version.
    fn part(&mut self, name: &'static str) -> Result<u32> {
        let version = self.u32()?;
        if self.u32()? == checksum(name) && self.u32()? as usize == name.len() {
            Ok(version)
        } else {
            Err(Error::Damaged(name))
        }
    }

    /// A part of this version, whose first number says that there is something in it.
    fn full(&mut self, name: &'static str, version: u32) -> Result<()> {
        if self.part(name)? == version && self.u32()? == 1 { Ok(()) } else { Err(Error::Damaged(name)) }
    }

    fn text(&mut self) -> Result<String> {
        let length = self.count(1)?;
        let text = self.data[self.at..self.at + length].iter().map(|b| char::from(*b)).collect();
        self.at += length;
        Ok(text)
    }

    fn field(&mut self) -> Result<[u32; 2]> {
        self.part("PatternCursor")?;
        Ok([self.u32()?, self.u32()?])
    }

    fn fine(&mut self) -> Result<[u32; 2]> {
        self.part("ElevationCursor")?;
        Ok([self.u32()?, self.u32()?])
    }

    fn id(&mut self) -> Result<()> {
        self.part("logic UniqueId")?;
        self.skip(2)
    }

    /// One number for every field.
    fn layer(&mut self, fields: usize) -> Result<Vec<u32>> {
        let from = self.at;
        self.skip(fields)?;
        let bytes = self.data[from..self.at].chunks_exact(4);
        Ok(bytes.map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
    }

    /// A field's animal, which is somewhere on its way.
    fn animal(&mut self) -> Result<()> {
        self.skip(1)?;
        self.part("Resources Animal")?;
        self.id()?;
        self.skip(1)?;
        self.field()?;
        self.part("Navy Movement")?;
        self.part("Resources Path")?;
        self.part("Movement Path Base")?;
        if self.u32()? != 0 {
            for _ in 0..self.count(20)? {
                self.field()?;
            }
            self.skip(3)?;
        }
        self.field()?;
        self.part("Movement Base")?;
        for _ in 0..3 {
            self.field()?;
        }
        self.part("Movement Interpolator")?;
        self.skip(5)?;
        self.id()
    }
}

impl Map {
    /// `data`: the contents of a `.s2m`, unwrapped.
    pub fn parse(data: &[u8]) -> Result<Map> {
        let mut r = Reader { data, at: 0 };
        if r.part("MapInfo")? != 7 {
            return Err(Error::Damaged("a map of another version"));
        }
        let starts = (0..r.count(20)?).map(|_| r.field()).collect::<Result<Vec<_>>>()?;
        let name = r.text()?;
        let [width, height] = [r.u32()?, r.u32()?];
        if !(1..=1024).contains(&width) || !(1..=1024).contains(&height) {
            return Err(Error::Damaged("a map's size"));
        }
        // Who plays, what the goal is, which map it is
        r.skip(8 + 8 * 4 + 3)?;
        r.part("Core UUID")?;
        r.skip(1 + 4)?;

        // What a mission waits for
        if r.part("LogicSystem")? != 7 {
            return Err(Error::Damaged("LogicSystem"));
        }
        r.skip(2 + 1 + 3)?;
        r.full("TriggerSystem", 0)?;
        for _ in 0..r.count(60)? {
            r.full("TriggerObject", 1)?;
            r.id()?;
            r.skip(1)?;
            r.field()?;
            r.skip(2)?;
            r.text()?;
            r.skip(2)?;
        }
        r.skip(1)?;

        r.full("MapSystem", 0)?;
        let same = |size: [u32; 2], name: &'static str| {
            if size == [width, height] { Ok(()) } else { Err(Error::Damaged(name)) }
        };
        same([r.u32()?, r.u32()?], "MapSystem")?;
        let fields = width as usize * height as usize;
        r.full("ElevationMap", 1)?;
        r.skip(1)?;
        let [wide, high] = [width, height].map(|n| n * FINE + 1);
        if [r.u32()?, r.u32()?] != [wide, high] {
            return Err(Error::Damaged("ElevationMap"));
        }
        let heights = r.layer(wide as usize * high as usize)?.into_iter().map(|h| h as i32).collect();
        r.full("PatternMap", 0)?;
        same([r.u32()? / height, height], "PatternMap")?;
        let patterns = r.layer(fields)?;
        // What may be done on a field, what is below it, whose it is, who has seen it
        r.full("GridStatesMap", 0)?;
        r.skip(1 + fields)?;
        for (name, each) in [("Map Resources", 2), ("Map Territory", 1), ("Map Exploration", 8)] {
            r.part(name)?;
            r.skip(1)?;
            same([r.u32()?, r.u32()?], name)?;
            r.skip(fields * each)?;
        }
        r.full("Map Continents", 1)?;
        r.skip(2 + fields)?;
        for _ in 0..r.count(48)? {
            r.part("Map Continent")?;
            r.skip(3 + 4)?;
            for _ in 0..r.count(20)? {
                r.field()?;
            }
            let next = r.count(4)?;
            r.skip(next)?;
        }
        r.skip(1)?;

        r.full("resources", 4)?;
        let mut deposits = Vec::new();
        for _ in 0..r.count(108)? {
            let kind = r.u32()?;
            r.part("deposit")?;
            r.id()?;
            let field = r.field()?;
            r.id()?;
            let fine = r.fine()?;
            let size = f32::from_bits(r.u32()?);
            r.skip(2)?;
            deposits.push(Deposit { kind, field, fine, size });
        }
        for _ in 0..r.count(200)? {
            r.animal()?;
        }
        r.full("Resources AnimalRespawn", 0)?;
        r.skip(4 + 2)?;

        r.full("DoodadsSystem", 0)?;
        let mut doodads = Vec::new();
        for list in 0..3 {
            for _ in 0..r.count(56)? {
                let kind = r.u32()?;
                r.part("DoodadsObject")?;
                r.id()?;
                doodads.push(Doodad { kind, fine: r.fine()?, blocks: list == 2 });
            }
        }

        let on = |[x, y]: [u32; 2]| x < width && y < height;
        let on_fine = |[x, y]: [u32; 2]| x < wide && y < high;
        let right = starts.iter().all(|s| on(*s))
            && deposits.iter().all(|d| on(d.field) && on_fine(d.fine))
            && doodads.iter().all(|d| on_fine(d.fine));
        if !right {
            return Err(Error::Damaged("something lies beside a map"));
        }
        Ok(Map { name, width, height, starts, heights, patterns, deposits, doodads })
    }

    /// Where a field lies on the fine grid.
    pub fn fine([x, y]: [u32; 2]) -> [u32; 2] {
        [x * FINE + y % 2 * (FINE / 2), y * FINE]
    }
}

/// What the game calls its kinds of ground, trees or things, by the numbers that a map has for
/// them: from one of the lists in `scripts/properties`.
pub fn names(list: &[u8]) -> HashMap<u32, String> {
    // `own = properties.xx_create("number")`, and then
    // `properties.xx_setGfxName(own, "name" …)`
    let mut numbers: HashMap<&str, u32> = HashMap::new();
    let mut names = HashMap::new();
    let text = String::from_utf8_lossy(list);
    for line in text.lines().map(|l| l.split("--").next().unwrap_or_default().trim()) {
        let quoted = || line.split('"').nth(1);
        if let Some((own, _)) = line.split_once('=').filter(|(_, call)| call.contains("_create")) {
            if let Some(number) = quoted().and_then(|n| u32::from_str_radix(n, 16).ok()) {
                numbers.insert(own.trim(), number);
            }
        } else if let Some((_, rest)) = line.split_once("_setGfxName") {
            let own = rest.trim_start().trim_start_matches('(').split(',').next().unwrap_or_default();
            if let (Some(number), Some(name)) = (numbers.get(own.trim()), quoted()) {
                names.insert(*number, name.to_lowercase());
            }
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_are_those_of_zlib() {
        assert_eq!(checksum("MapInfo"), 0xc835_b682);
        assert_eq!(checksum("123456789"), 0xcbf4_3926);
    }

    #[test]
    fn a_list_tells_names() {
        let list = br#"
            tree_01     = properties.dp_create("7e99ce73")
            -- stone_01 = properties.dp_create("1")
            properties.dp_setName      (tree_01,"BirchA")
            properties.dp_setGfxName		(tree_01,"Tree_01",0) -- big
            properties.dp_setGfxName   (nobody,"x",0)"#;
        assert_eq!(names(list), HashMap::from([(0x7e99_ce73, "tree_01".to_owned())]));
    }

    #[test]
    fn nonsense_is_no_map() {
        assert!(Map::parse(&[]).is_err());
        assert!(Map::parse(&[7; 4096]).is_err());
    }
}
