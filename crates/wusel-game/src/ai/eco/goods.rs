//! What the economy of a normal tribe makes, where and of what.

use crate::ids::good;

/// Building types used by the economic AI.
pub mod b {
    pub const WOODCUTTER: u16 = 1;
    pub const FORESTER: u16 = 2;
    pub const SAWMILL: u16 = 3;
    pub const STONECUTTER: u16 = 4;
    pub const WATERWORKS: u16 = 5;
    pub const FISHER: u16 = 6;
    pub const HUNTER: u16 = 7;
    pub const SLAUGHTER: u16 = 8;
    pub const MILL: u16 = 9;
    pub const BAKERY: u16 = 10;
    pub const GRAINFARM: u16 = 11;
    pub const RANCH: u16 = 12;
    pub const STONEMINE: u16 = 14;
    pub const IRONMINE: u16 = 15;
    pub const GOLDMINE: u16 = 16;
    pub const COALMINE: u16 = 17;
    pub const SULFURMINE: u16 = 18;
    pub const SMELTGOLD: u16 = 19;
    pub const SMELTIRON: u16 = 20;
    pub const TOOLSMITH: u16 = 21;
    pub const WEAPONSMITH: u16 = 22;
    pub const BARRACKS: u16 = 24;
    pub const CHARCOAL: u16 = 25;
    pub const AMMOMAKER: u16 = 28;
    pub const VINEYARD: u16 = 35;
    pub const AGAVEFARM: u16 = 36;
    pub const TEQUILA: u16 = 37;
    pub const BEEKEEPER: u16 = 38;
    pub const MEAD: u16 = 39;
    pub const RES_MEDIUM: u16 = 41;
    pub const RES_BIG: u16 = 42;
    pub const SMALLTEMPLE: u16 = 43;
    pub const BIGTEMPLE: u16 = 44;
    pub const SMALLTOWER: u16 = 46;
    pub const BIGTOWER: u16 = 47;
    pub const OILMAKER: u16 = 81;
    pub const BREWERY: u16 = crate::ids::building::BREWERY;
    pub const RICEFARM: u16 = crate::ids::building::RICEFARM;
    pub const DISTILLERY: u16 = crate::ids::building::DISTILLERY;
    pub const SUNFLOWERFARM: u16 = 82;
}

/// Goods not in `ids::good`.
pub(in crate::ai) mod gd {
    pub const AGAVE: u8 = 1;
    pub const GOAT: u8 = 13;
    pub const GOLDORE: u8 = 15;
    pub const HONEY: u8 = 19;
    pub const IRONORE: u8 = 21;
    pub const MEAD: u8 = 23;
    pub const PICKAXE: u8 = 25;
    pub const PIG: u8 = 26;
    pub const ROD: u8 = 27;
    pub const SAW: u8 = 28;
    pub const SCYTHE: u8 = 29;
    pub const SHEEP: u8 = 30;
    pub const SULFUR: u8 = 33;
    pub const TEQUILA: u8 = 35;
    pub const WINE: u8 = 37;
    pub const GOOSE: u8 = 39;
    pub const OIL: u8 = 41;
    pub const SUNFLOWER: u8 = 42;
    pub const FLOUR: u8 = 12;
    /// Placeholder: the tribe's animal (resolved by `animal`).
    pub const ANIMAL: u8 = 255;
}

/// The tribe's slaughter animal (note ¹).
pub(super) fn animal(tribe: u8) -> u8 {
    match tribe {
        1 => gd::PIG,
        2 => gd::GOAT,
        4 => gd::GOOSE,
        // (all of the third game keep pigs)
        _ if crate::folk::get(tribe).is_some() => gd::PIG,
        _ => gd::SHEEP,
    }
}

/// Production data.
#[derive(Clone, Copy)]
pub struct Prod {
    pub btype: u16,
    pub max_dist: i32,
    pub min_wl: i32,
    pub inputs: [u8; 2],
    pub output: u8,
    pub tool: u8,
    /// Resource code, `NONE` = none.
    pub res: i32,
    pub cap: i32,
}

const NONE: i32 = i32::MIN;

const fn p(
    btype: u16,
    max_dist: i32,
    min_wl: i32,
    inputs: [u8; 2],
    output: u8,
    tool: u8,
    res: i32,
    cap: i32,
) -> Prod {
    Prod {
        btype,
        max_dist,
        min_wl,
        inputs,
        output,
        tool,
        res,
        cap,
    }
}

const PROD: &[Prod] = &[
    p(b::WOODCUTTER, 70, 20, [0, 0], good::LOG, good::AXE, 112, 22),
    p(b::FORESTER, 20, 5, [0, 0], 0, 0, NONE, 50),
    p(
        b::SAWMILL,
        70,
        0,
        [good::LOG, 0],
        good::BOARD,
        gd::SAW,
        NONE,
        51,
    ),
    p(
        b::STONECUTTER,
        40,
        0,
        [0, 0],
        good::STONE,
        gd::PICKAXE,
        96,
        20,
    ),
    p(b::WATERWORKS, 200, 0, [0, 0], good::WATER, 0, NONE, 83),
    p(b::FISHER, 20, 0, [0, 0], good::FISH, gd::ROD, 0, 42),
    p(b::HUNTER, 20, 10, [0, 0], good::MEAT, good::BOW, 112, 40),
    p(
        b::SLAUGHTER,
        140,
        0,
        [gd::ANIMAL, 0],
        good::MEAT,
        good::AXE,
        NONE,
        91,
    ),
    p(b::MILL, 40, 0, [good::GRAIN, 0], gd::FLOUR, 0, NONE, 111),
    p(
        b::BAKERY,
        140,
        0,
        [gd::FLOUR, good::WATER],
        good::BREAD,
        0,
        NONE,
        30,
    ),
    p(b::GRAINFARM, 40, 0, [0, 0], good::GRAIN, gd::SCYTHE, -3, 25),
    p(
        b::RANCH,
        40,
        0,
        [good::GRAIN, good::WATER],
        gd::ANIMAL,
        0,
        NONE,
        40,
    ),
    p(
        b::STONEMINE,
        80,
        0,
        [0, 0],
        good::STONE,
        gd::PICKAXE,
        80,
        50,
    ),
    p(
        b::IRONMINE,
        200,
        0,
        [0, 0],
        gd::IRONORE,
        gd::PICKAXE,
        32,
        59,
    ),
    p(
        b::GOLDMINE,
        200,
        0,
        [0, 0],
        gd::GOLDORE,
        gd::PICKAXE,
        48,
        71,
    ),
    p(b::COALMINE, 200, 0, [0, 0], good::COAL, gd::PICKAXE, 16, 77),
    p(
        b::SULFURMINE,
        20,
        0,
        [0, 0],
        gd::SULFUR,
        gd::PICKAXE,
        64,
        67,
    ),
    p(
        b::SMELTGOLD,
        200,
        0,
        [gd::GOLDORE, good::COAL],
        good::GOLDBAR,
        0,
        NONE,
        43,
    ),
    p(
        b::SMELTIRON,
        60,
        0,
        [good::COAL, gd::IRONORE],
        good::IRONBAR,
        0,
        NONE,
        48,
    ),
    p(
        b::TOOLSMITH,
        80,
        0,
        [good::COAL, gd::IRONORE],
        0,
        good::HAMMER,
        NONE,
        50,
    ),
    p(
        b::WEAPONSMITH,
        200,
        0,
        [good::IRONBAR, good::COAL],
        good::SWORD,
        good::HAMMER,
        NONE,
        37,
    ),
    p(b::BARRACKS, 20, 0, [0, 0], 0, 0, NONE, 500),
    p(b::CHARCOAL, 20, 0, [good::LOG, 0], good::COAL, 0, NONE, 500),
    p(b::AMMOMAKER, 20, 0, [0, 0], 0, 0, NONE, 500),
    p(b::VINEYARD, 20, 0, [0, 0], gd::WINE, 0, -2, 17),
    p(b::AGAVEFARM, 70, 0, [0, 0], gd::AGAVE, 0, -6, 500),
    p(
        b::TEQUILA,
        70,
        0,
        [gd::AGAVE, good::WATER],
        gd::TEQUILA,
        0,
        NONE,
        500,
    ),
    p(b::BEEKEEPER, 70, 0, [0, 0], gd::HONEY, 0, -4, 500),
    p(
        b::MEAD,
        70,
        0,
        [gd::HONEY, good::WATER],
        gd::MEAD,
        0,
        NONE,
        500,
    ),
    p(b::SUNFLOWERFARM, 70, 0, [0, 0], gd::SUNFLOWER, 0, -4, 500),
    p(
        b::OILMAKER,
        70,
        0,
        [gd::SUNFLOWER, 0],
        gd::OIL,
        0,
        NONE,
        500,
    ),
    p(b::BREWERY, 70, 0, [good::GRAIN, good::WATER], good::BEER, 0, NONE, 500),
    p(b::RICEFARM, 70, 0, [0, 0], good::RICE, 0, -4, 500),
    p(b::DISTILLERY, 70, 0, [good::RICE, good::COAL], good::LIQUOR, 0, NONE, 500),
    p(40, 20, 0, [0, 0], 0, 0, NONE, 500),
    p(b::RES_MEDIUM, 20, 0, [0, 0], 0, 0, NONE, 500),
    p(b::RES_BIG, 20, 0, [0, 0], 0, 0, NONE, 500),
    p(b::SMALLTEMPLE, 200, 0, [0, 0], 0, 0, NONE, 500),
    p(b::BIGTEMPLE, 200, 0, [0, 0], 0, 0, NONE, 500),
];

pub fn prod(btype: u16) -> Option<&'static Prod> {
    PROD.iter().find(|p| p.btype == btype)
}

/// The tribe's drink and its producer.
pub(in crate::ai) fn drink(tribe: u8) -> (u8, u16) {
    if let Some(f) = crate::folk::get(tribe) {
        return (f.drink, f.brewing[f.brewing.len() - 1]);
    }
    match tribe {
        1 => (gd::MEAD, b::MEAD),
        2 => (gd::TEQUILA, b::TEQUILA),
        4 => (gd::OIL, b::OILMAKER),
        _ => (gd::WINE, b::VINEYARD),
    }
}

/// Production chain of a good, raw-material end first.
pub(in crate::ai) fn chain(good_: u8, tribe: u8) -> Vec<u16> {
    match good_ {
        good::BOARD => vec![b::WOODCUTTER, b::SAWMILL],
        good::STONE => vec![b::STONECUTTER],
        good::SWORD => vec![b::COALMINE, b::SMELTIRON, b::WEAPONSMITH],
        good::IRONBAR => vec![b::COALMINE, b::SMELTIRON],
        good::GOLDBAR => vec![b::GOLDMINE, b::SMELTGOLD],
        good::FISH => vec![b::FISHER],
        good::BREAD => vec![b::GRAINFARM, b::MILL, b::BAKERY],
        good::MEAT => vec![b::GRAINFARM, b::RANCH, b::SLAUGHTER],
        good::LOG => vec![b::WOODCUTTER],
        gd::TEQUILA if tribe == 2 => vec![b::AGAVEFARM, b::TEQUILA],
        gd::WINE if tribe == 0 => vec![b::VINEYARD],
        gd::MEAD if tribe == 1 => vec![b::BEEKEEPER, b::MEAD],
        gd::OIL if tribe == 4 => vec![b::SUNFLOWERFARM, b::OILMAKER],
        _ => crate::folk::get(tribe).filter(|f| f.drink == good_).map_or_else(Vec::new, |f| f.brewing.clone()),
    }
}

/// Building type planned to produce a good (capacity trees).
pub(super) fn producer(good_: u8, tribe: u8) -> Option<u16> {
    Some(match good_ {
        good::LOG => b::WOODCUTTER,
        good::BOARD => b::SAWMILL,
        good::STONE => b::STONECUTTER,
        good::COAL => b::COALMINE,
        gd::IRONORE => b::IRONMINE,
        gd::GOLDORE => b::GOLDMINE,
        good::IRONBAR => b::SMELTIRON,
        good::GOLDBAR => b::SMELTGOLD,
        good::SWORD => b::WEAPONSMITH,
        good::FISH => b::FISHER,
        good::MEAT => b::SLAUGHTER,
        gd::FLOUR => b::MILL,
        good::GRAIN => b::GRAINFARM,
        good::BREAD => b::BAKERY,
        good::WATER => b::WATERWORKS,
        gd::WINE => b::VINEYARD,
        gd::AGAVE => b::AGAVEFARM,
        gd::TEQUILA => b::TEQUILA,
        gd::HONEY => b::BEEKEEPER,
        gd::MEAD => b::MEAD,
        gd::SUNFLOWER => b::SUNFLOWERFARM,
        gd::OIL => b::OILMAKER,
        gd::SULFUR => b::SULFURMINE,
        good::BEER => b::BREWERY,
        good::RICE => b::RICEFARM,
        good::LIQUOR => b::DISTILLERY,
        x if x == animal(tribe) => b::RANCH,
        _ => return None,
    })
}
