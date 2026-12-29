// SPDX-License-Identifier: GPL-3.0-or-later

//! What grows, lies and stands on the maps of The Settlers IV, by the numbers of its files.

use crate::maps::{Game, What, made, rock, small, tree};
use crate::set::Found;
use wusel_formats::defines::MAP_OBJECT_TYPES;

/// How one of them is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown {
    Stands(What),
    /// A tree that falls just now
    Falls(What),
    /// One that has fallen
    Lies(What),
    /// What a geologist has found, and how much of it (0 to 2)
    Sign(Found, u8),
    /// A mark for the editor or the like, which nobody sees; waves, which the sea has by itself
    Nothing,
    /// Nobody has said yet what it looks like
    Unknown,
}

/// Its name in the files, without what they all have in common.
pub fn name(object: u16) -> &'static str {
    let name = MAP_OBJECT_TYPES.iter().find(|(n, _)| *n == i32::from(object)).map_or("", |(_, name)| *name);
    name.trim_start_matches("OBJECT_")
}

/// Two pictures of each tree, which differ a little (see examples/species.rs).
const TREES: [[What; 2]; 11] = [
    [tree("round", 1.0), tree("roundblue", 1.0)],
    [tree("gnarled", 1.05); 2],
    [tree("birch", 1.0); 2],
    [tree("large", 1.0); 2],
    [tree("fir", 0.95); 2],
    [tree("palm", 1.1); 2],
    [tree("mossy", 1.0); 2],
    [tree("pine", 1.05); 2],
    [tree("willow", 1.0); 2],
    [tree("tallpalm", 1.15); 2],
    [tree("banana", 1.0); 2],
];

const TREE: std::ops::RangeInclusive<u16> = 1..=40;

/// `stage`: how far it has grown. Trees: 0 to 2 while they grow, 3 grown, 4 falling, then lying, and from 10 on
/// there is only the stump. Plants of fields: 3 is ripe, 4 cut, 5 rotten.
pub fn object(number: u16, stage: u8) -> Shown {
    let Some(what) = looks(number, stage) else { return Shown::Unknown };
    if !TREE.contains(&number) {
        return what;
    }
    let Shown::Stands(what) = what else { return what };
    match stage {
        0..=2 => Shown::Stands(What { size: what.size * (0.25 + 0.2 * f32::from(stage)), ..what }),
        3 => Shown::Stands(what),
        4 => Shown::Falls(what),
        5..=9 => Shown::Lies(what),
        _ => Shown::Stands(small("stump", 1.0)),
    }
}

fn looks(number: u16, stage: u8) -> Option<Shown> {
    let name = name(number);
    // (the last number in it, which is the first one for most)
    let digits = name.trim_end_matches(|c: char| !c.is_ascii_digit());
    let last = digits.len() - digits.chars().rev().take_while(char::is_ascii_digit).count();
    let which = digits[last..].parse::<usize>().unwrap_or(1);
    let begins = |with: &str| name.starts_with(with);
    // Plants of fields and gardens grow in three steps
    let grown = [0.3, 0.55, 0.8, 1.0, 0.3, 0.5][usize::from(stage.min(5))];
    let plant = |file, size: f32| small(file, size * grown);
    Some(Shown::Stands(match number {
        1..=22 => TREES[usize::from((number - 1) / 2)][usize::from((number - 1) % 2)],
        23..=40 => tree("dead", 0.9),
        // Editors' marks
        86 | 272..=278 => return Some(Shown::Nothing),
        256..=271 => return Some(Shown::Nothing),
        _ if begins("STONEMINE") || begins("DARKSTONEMINE") => Game::Fourth.granite(which as f32 / 12.0),
        _ if begins("STONEBROWN") => rock("sandstone", 0.9),
        _ if begins("STONEGREY") => rock("palestone", 0.9),
        _ if begins("STONEDARK") => rock("darkstone", 0.9),
        _ if begins("REEVE") => rock("palestone", 0.7),
        _ if begins("CACTUS") => rock("cactus", 1.0),
        _ if begins("GRASS") => small("grass", 1.5),
        _ if begins("BUSH") => rock(["bush", "bush", "flowerbush"][which % 3], 1.0),
        _ if name.contains("BUSH") => rock("bush", 1.0),
        _ if begins("REED") => small("reed", 1.0),
        _ if begins("SEEWEED") => small("seaweed", 1.0),
        _ if begins("MUSSEL") => small("shell", 1.0),
        _ if begins("WATERLILY") => small("lily", 1.0),
        _ if begins("BRANCH") => small("branch", 1.0),
        _ if begins("FOLIAGE") => small("leaves", 1.0),
        _ if begins("MUSHROOMCYCLE") => small("mushroomring", 1.0),
        _ if begins("MUSHROOM_DARK") || begins("EVILMUSHROOM") => small("darkmushroom", 0.9),
        _ if begins("MUSHROOM") => [small("toadstool", 1.25), small("mushroom", 1.1), small("mushroom", 1.2)][(which + 2) % 3],
        _ if begins("FLOWERPATCH") || begins("SPECIAL_FLOWER") => small("redflowers", 1.2),
        _ if begins("FLOWER") => small(["flowers", "whiteflowers"][which / 2 % 2], 1.0),
        _ if begins("SUNFLOWER") => plant("sunflowers", 1.0),
        _ if begins("WHEAT") => match stage {
            0..=3 => Game::Fourth.field(false, (f32::from(stage) + 0.5) / 4.0),
            _ => small(crate::maps::STUBBLE, 0.5),
        },
        _ if begins("GRAPE") => Game::Fourth.field(true, (f32::from(stage.min(3)) + 0.5) / 4.0),
        _ if begins("AGAVE") => plant("agave", 1.0),
        _ if begins("SHADOWHERB") => plant("fern", 1.3),
        _ if begins("HIVE") => made("hive", 1.0),
        _ if begins("SHIELD") => {
            let found = [("COAL", Found::Coal), ("GOLD", Found::Gold), ("IRON", Found::Iron), ("STONE", Found::Stones), ("SULFUR", Found::Sulfur)];
            let found = found.into_iter().find(|(word, _)| name.contains(word));
            return Some(found.map_or(Shown::Sign(Found::Nothing, 0), |(_, found)| Shown::Sign(found, (which.clamp(1, 3) - 1) as u8)));
        }
        _ if begins("SKELETON") => made(["skeleton", "bones"][which % 2], 1.0),
        _ if begins("WRECK") => made("wreck", 0.6),
        _ if begins("WAGGON") => made("wagon-wreck", 1.0),
        _ if begins("CELTICCROSS") || begins("GRAVE") => made("cross", 1.0),
        _ if begins("GATE") => made("gate", 0.6),
        _ if begins("RUIN") => made("towerruin", 0.8),
        _ if begins("SNOWMAN") || begins("DARKSNOWMAN") => made("snowman", 1.0),
        _ if begins("DARKROPE") => made("spire", 0.6),
        _ if begins("JUNGLE_TREE") => tree("large", 1.1),
        _ if begins("PALMPLANT") => tree("lowpalm", 1.0),
        _ if begins("WELL") => made("well", 1.0),
        _ if begins("POND") => made("pond", 1.0),
        _ if begins("DARKPOND") => made("dark-pond", 1.0),
        _ if begins("SCARECROW") => made("scarecrow", 1.0),
        _ if begins("PEG") => made("peg", 1.0),
        _ if begins("RUNESTONE") => made("runestone", 1.0),
        _ if begins("MOAI") => made("moai", 1.0),
        _ if begins("COLUMN") => made(["column", "broken-column"][which % 2], 1.0),
        _ if begins("CASTLE") => made("castleruin", 0.8),
        _ if begins("PHAROS") => made("pharos", 1.0),
        _ if begins("COLOSSUS") => made("colossus", 1.0),
        _ if begins("ALCHEMIST") => made("alchemist", 1.0),
        _ if begins("TROJANHORSEDESTR") => made("horse-wreck", 1.0),
        _ if begins("TROJANHORSE_BUILD") => made("horse-frame", 1.0),
        _ if begins("TROJANHORSE") => made("horse", 1.0),
        _ if begins("MINESET") || begins("DARKMINESET") => made("mineset", 1.0),
        _ if begins("DARKSPITTER") => made("spitter", 1.0),
        _ if begins("BASE_MORBUS") => made("morbus", 1.0),
        _ if begins("FLAG") || begins("STANDARTE") => What { file: "flag", size: 1.0, left: None, sort: crate::maps::Sort::Flag(which) },
        153..=156 => made(["column", "broken-column"][usize::from(number % 2)], 1.0),
        157..=159 => made("fallen-column", 1.0),
        _ => return None,
    }))
}

/// The models of all of them.
pub fn names() -> impl Iterator<Item = &'static str> {
    let all = (1..=290).flat_map(|number| (0..=5).filter_map(move |stage| match object(number, stage) {
        Shown::Stands(what) | Shown::Falls(what) | Shown::Lies(what) => Some(what.file),
        _ => None,
    }));
    all.chain(["stump"]).collect::<std::collections::BTreeSet<_>>().into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A number that is forgotten here is a hole in somebody's map.
    #[test]
    fn everything_has_a_look() {
        let known = MAP_OBJECT_TYPES.iter().filter(|(n, _)| *n > 0);
        let missing: Vec<_> = known.filter(|(n, _)| object(*n as u16, 3) == Shown::Unknown).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn trees_grow_and_fall() {
        let size = |stage| match object(1, stage) {
            Shown::Stands(what) => what.size,
            _ => 0.0,
        };
        assert!(size(0) < size(1) && size(1) < size(2) && size(2) < size(3));
        assert!(matches!((object(1, 4), object(1, 6)), (Shown::Falls(_), Shown::Lies(_))));
        assert!(matches!(object(1, 12), Shown::Stands(What { file: "stump", .. })));
        assert_eq!(object(202, 0), Shown::Sign(Found::Iron, 2));
    }
}
