// SPDX-License-Identifier: GPL-3.0-or-later

//! All maps of the first two games in 3D: nothing of what they have on them may be missing there.

use crate::common::*;
use crate::solid::solid_of;
use crate::tenth::sources;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use wusel_formats_s1::map::{Map as World, Size as WorldSize};
use wusel_formats_s1::mission::MISSIONS;
use wusel_formats_s2::Map;
use wusel_formats_s2::map::{Layer, Object};
use wusel_s2::State;
use wusel_s2::data::Nation;
use wusel_s2::object::Kind;
use wusel_s2::settings::{PlayerSetup, Settings};
use wusel_view_3d::maps::{Game, first_object};

fn find(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for path in entries.flatten().map(|e| e.path()) {
        if path.is_dir() {
            find(&path, found);
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("swd") || e.eq_ignore_ascii_case("wld")) {
            found.push(path);
        }
    }
}

/// The maps of all editions of the second game, each once.
fn maps() -> Vec<(String, Map)> {
    let mut found = Vec::new();
    let more = std::env::var_os("MORE_MAPS").map(PathBuf::from);
    folders().iter().map(|f| f.join("DATA")).chain(more).for_each(|folder| find(&folder, &mut found));
    let mut known = BTreeSet::new();
    let mut all = Vec::new();
    for path in found {
        let bytes = std::fs::read(&path).unwrap();
        // (one edition has a damaged one where the game never looks)
        if let (true, Ok(map)) = (known.insert(bytes.clone()), Map::parse(&bytes))
            && map.landscape().is_ok()
        {
            all.push((path.file_stem().unwrap().to_string_lossy().into_owned(), map));
        }
    }
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

#[test]
fn everything_on_all_maps_has_a_model() {
    let mut without = BTreeMap::<String, usize>::new();
    for (name, map) in maps() {
        let landscape = map.landscape().unwrap();
        let mut miss = |what: String| *without.entry(format!("{name}: {what}")).or_default() += 1;
        for (x, y) in (0..map.header.height).flat_map(|y| (0..map.header.width).map(move |x| (x, y))) {
            match map.object(x, y) {
                Some(Object::Unknown { kind, index }) => miss(format!("object {kind:#x} {index:#x}")),
                Some(Object::Decoration { picture, .. }) if Game::Second.lying(picture).is_none() => miss(format!("{picture:?}")),
                _ => {}
            }
            let (one, two) = map.terrains(x, y);
            [one, two].into_iter().filter(|id| landscape.terrain(*id).is_none()).for_each(|id| miss(format!("ground {id:#x}")));
            let animal = map.at(Layer::Animals, x, y);
            if animal > 0 && map.animal(x, y).is_none() {
                miss(format!("animal {animal}"));
            }
        }
        map.extra_animals.iter().filter(|a| !(1..=6).contains(&a.id)).for_each(|a| miss(format!("animal beside the layers {}", a.id)));
    }
    for mission in MISSIONS {
        let world = World::generate(mission.map, WorldSize::MISSION);
        for (x, y) in (0..WorldSize::MISSION.rows()).flat_map(|y| (0..WorldSize::MISSION.columns()).map(move |x| (x, y))) {
            let object = world.cell(x as i32, y as i32).object;
            if object > 0 && first_object(object).is_none() {
                *without.entry(format!("{}: {object}", mission.password)).or_default() += 1;
            }
        }
    }
    assert!(without.is_empty(), "{without:#?}");
}

fn players(map: &Map) -> Vec<PlayerSetup> {
    let nations = [Nation::Africans, Nation::Japanese, Nation::Romans, Nation::Vikings];
    (0..map.start_positions().len()).map(|i| PlayerSetup::human(nations[i % 4])).collect()
}

/// Every kind of thing that lies about somewhere, on as few maps as it takes: there is a model of it at its place.
#[test]
fn all_that_lies_about_stands_there_in_3d() {
    let Some(sources) = sources() else { return };
    let mut seen = BTreeSet::new();
    for (name, map) in maps() {
        let state = State::from_map(&map, &players(&map), Settings::default()).unwrap();
        let lies: BTreeSet<_> = state
            .objects()
            .filter_map(|(_, o)| match &o.kind {
                Kind::Decoration(d) => Some((d.picture.archive, d.picture.index)),
                _ => None,
            })
            .collect();
        if lies.is_subset(&seen) {
            continue;
        }
        seen.extend(lies);
        let Some(mut desk) = solid_of(sources.clone(), state, &[None], (320, 240)) else { return };
        desk.wait(0.5);
        desk.draw(&format!("map-{name}"));
        assert_eq!(desk.table.solid_gaps(), [], "{name}");
    }
}
