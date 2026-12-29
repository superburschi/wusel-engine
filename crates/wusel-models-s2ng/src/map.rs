// SPDX-License-Identifier: GPL-3.0-or-later

//! The game's own maps (`maps/….s2m`), as land for `wusel-view-3d`.

use anyhow::{Context, Result};
use wusel_formats_s2ng::Data;
use wusel_formats_s2ng::map::{FIELD, FINE, Map, STEP, WATER, names};
use wusel_land::{Cover, Ground, Shape, chance};
use wusel_view_3d::maps::{Country, Game, Known, Scale, Thing, What, corner, rock, small, tree};

/// What the Tenth calls the pictures of its ground, for green, desert and lava country.
fn paved(name: &str) -> Ground {
    let (country, rest) = name.split_once('_').unwrap_or(("", name));
    let (what, number) = rest.split_once('_').unwrap_or((rest, "0"));
    match (country, what, number.parse().unwrap_or(0)) {
        (_, "water" | "seaground", _) => Ground::Beach,
        ("l", _, _) => Ground::Lava,
        (_, "meadow", 1 | 7) => Ground::Flowers,
        ("z", "meadow", 2) => Ground::Earth,
        (_, "meadow", 4 | 6 | 9) => Ground::Steppe,
        (_, "meadow" | "acre", _) => Ground::Meadow,
        (_, "ground", _) => Ground::Steppe,
        (_, "sand", 0) => Ground::Beach,
        (_, "sand", _) | (_, "earth", _) => Ground::Desert,
        (_, "rock", 7 | 8) => Ground::HighMeadow,
        (_, "rock", 3 | 6) => Ground::Scree,
        (_, "rock", 9 | 10) => Ground::Earth,
        (_, "rock" | "border", _) => Ground::Rock,
        (_, "snow", _) => Ground::Snow,
        (_, "swamp", 2) => Ground::Steppe,
        (_, "swamp", _) => Ground::Swamp,
        (_, "pavement", _) => Ground::Path,
        _ => Ground::Meadow,
    }
}

/// What stands for a tree, a stone or anything small of the Tenth.
fn grown(name: &str, size: f32) -> Option<What> {
    let end = name.trim_start_matches(|c: char| !c.is_ascii_digit());
    let number: usize = end.parse().unwrap_or(1);
    let what = match name.trim_end_matches(|c: char| c.is_ascii_digit()) {
        "tree_" => [
            tree("birch", 1.0),
            tree("birch", 1.05),
            tree("birch", 1.0),
            tree("round", 0.85),
            tree("round", 0.98),
            tree("round", 1.12),
            tree("fir", 0.95),
            tree("fir", 1.05),
            tree("palm", 0.85),
            tree("palm", 0.75),
            tree("cypress", 1.2),
            tree("gnarled", 0.95),
            tree("mossy", 1.0),
            tree("copper", 1.15),
        ][(number - 1).min(13)],
        "tree_lava" => tree("dead", 1.4),
        // (the first one is the largest)
        "stoneressource_" | "medstoneressource_" => Game::Tenth.granite((6.5 - number.min(6) as f32) / 6.0),
        "bush" => rock("bush", 0.95),
        "stone" => small("pebbles", 0.55),
        "deadtree" => small("branch", 1.6),
        "grass" => small("grass", 0.7),
        "cactus" => rock("cactus", 1.1),
        "plant" | "agave" => small("fern", 1.3),
        "fern" => small("fern", [1.4, 1.0, 0.7][(number - 1).min(2)]),
        "swampthing" | "swampcalmus" => small("reed", 1.2),
        "greenery" | "medgreenery" => match number {
            0..=2 => small("fern", 0.7),
            3..=8 => small("flowers", 0.9),
            9..=14 => small("whiteflowers", 0.9),
            _ => small("grass", 0.8),
        },
        "waterplant" | "waterlily" => small("lily", 1.2),
        "mushroom" => small(["toadstool", "mushroom"][number % 2], 0.75),
        "rock" | "medrock" => rock("palestone", [4.2, 4.6, 4.4, 5.0][(number - 1).min(3)]),
        _ => return None,
    };
    Some(What { size: what.size * (0.25 + 0.75 * size), ..what })
}

/// The map in this file of the game.
pub fn read(name: &str, data: &Data) -> Result<Known> {
    let list = |list: &str| Ok::<_, anyhow::Error>(names(&data.read(&format!("scripts/properties/{list}.lua"))?));
    let map = Map::parse(&data.read(name)?).with_context(|| name.to_owned())?;
    let [wide, high] = [map.width, map.height].map(|n| (n * FINE + 1) as i32);
    let field = FIELD / FINE as f32;
    // (as many pixels for a unit as in the second game)
    let scale = Scale { field, pixels: [14.0, 7.0], step: 0.0 };
    let shape = Shape { columns: wide + high / 2 + 1, rows: high, field, round: None };
    let grounds = list("patterns")?;
    let grounds: Vec<Ground> =
        map.patterns.iter().map(|n| grounds.get(n).map_or(Ground::Meadow, |name| paved(name))).collect();
    // In the corners beside the map is sea
    let (mut heights, mut cover) = (vec![0.0; shape.nodes()], vec![Ground::Water; shape.nodes()]);
    let coarse = Shape { columns: map.width as i32 * 2, rows: map.height as i32, field: FIELD, round: None };
    for (i, raw) in map.heights.iter().enumerate() {
        let (x, y) = (i as i32 % wide, i as i32 / wide);
        let node = corner(&shape, x, y);
        let n = shape.index(node);
        if *raw < WATER {
            heights[n] = WATER as f32 * STEP;
            continue;
        }
        heights[n] = *raw as f32 * STEP;
        // The kind of the field that is nearest, but not as if cut out with scissors
        let [east, north] = [(x as f32 + 0.5 * (y & 1) as f32) * field, y as f32 * wusel_land::DEEP * field];
        let bent = |k: f32| 0.9 * ((east * 0.9 + k).sin() * (north * 0.7 - k).cos() + 0.6 * (east * 1.9 - north * 1.3 + 3.0 * k).sin());
        // (one kind thins out into the other)
        let loose = |k: u32| 3.4 * (chance(i as u32 * 2 + k) - 0.5);
        let [column, row] = coarse.grid(east + bent(0.4) + loose(0), north + bent(2.1) + loose(1));
        let spot = coarse.spot(column, row);
        let near = (0..3).max_by(|a, b| spot.near[*a].total_cmp(&spot.near[*b])).unwrap_or(0);
        let (c, r) = spot.corners[near];
        let (r, last) = (r.clamp(0, map.height as i32 - 1), map.width as i32 - 1);
        let c = (c - (r + 1) / 2).clamp(0, last);
        cover[n] = grounds[(r * map.width as i32 + c) as usize];
    }
    let mut things = Vec::new();
    let (deposits, doodads) = (list("deposits")?, list("doodads")?);
    let put = |name: Option<&String>, [x, y]: [u32; 2], size: f32| {
        let what = grown(name?, size)?;
        Some(Thing { what, node: corner(&shape, x as i32, y as i32) })
    };
    things.extend(map.deposits.iter().filter_map(|d| put(deposits.get(&d.kind), d.fine, d.size)));
    things.extend(map.doodads.iter().filter_map(|d| put(doodads.get(&d.kind), d.fine, 1.0)));
    let start = map.starts.first().map_or([map.width / 2, map.height / 2], |s| *s);
    let start = Game::Tenth.node(&shape, (start[0] as i32, start[1] as i32));
    let cover = Cover::Nodes(cover);
    Ok(Known { game: Game::Tenth, shape, heights, cover, things, start, scale, large: 1.15, country: Country::Khaki })
}
