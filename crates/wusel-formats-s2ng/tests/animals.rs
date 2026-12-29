// SPDX-License-Identifier: GPL-3.0-or-later

//! Animals, donkeys and ships.

use wusel_formats_s2ng::animals::{Animal, Donkey};
use wusel_formats_s2ng::frames;
use wusel_formats_s2ng::houses::House;
use wusel_formats_s2ng::people::{Doing, People, Skeleton, Tribe};
use wusel_formats_s2ng::ships::Ships;
use wusel_formats_s2ng::stacks::Stacks;
use wusel_model::Model;

use crate::common::data;

/// The middle colour of what it wears.
fn colour(model: &Model) -> [u32; 3] {
    let rgba = &model.pictures[0].rgba;
    [0, 1, 2].map(|i| rgba.iter().skip(i).step_by(4).map(|c| u32::from(*c)).sum::<u32>() / (rgba.len() / 4) as u32)
}

#[test]
fn animals_of_the_woods() {
    let Some(data) = data() else { return };
    let animals = Animal::all(data).unwrap();
    assert_eq!(animals.iter().map(|a| &a.name[..]).collect::<Vec<_>>(), ["Deer", "Rabbit", "Elk"]);
    for animal in animals {
        let bones = Skeleton::read(data, &animal.model, animal.scale).unwrap();
        let model = bones.model(data, &animal.mesh, None).unwrap();
        let [low, high] = model.bounds().unwrap();
        println!("{} {low:?} {high:?} {:?}", animal.name, colour(&model));
        assert!(low[1].abs() < 0.3 && high[1] > 0.6 && high[1] < 5.0, "{animal:?}");
        // (longer than wide, so it looks to the north or to the south)
        assert!(high[2] - low[2] > high[0] - low[0], "{animal:?}");
        for (file, seconds) in [(&animal.stands, 1.5..12.0), (&animal.walks, 0.5..1.5), (&animal.dies, 4.0..12.0)] {
            let clip = bones.clip(data, file, 10.0, false).unwrap();
            assert!(seconds.contains(&clip.seconds), "{file} {}", clip.seconds);
        }
    }
}

/// Pigs are pink, though their model names a picture that isn't there.
#[test]
fn animals_in_the_yard() {
    let Some(data) = data() else { return };
    let houses = House::all(data).unwrap();
    let yard = |name: &str| houses.iter().find(|h| h.name == name).unwrap().yard.clone().unwrap();
    let pigs = yard("Piggerey");
    let bones = Skeleton::read(data, &pigs.model, 1.0).unwrap();
    let pig = bones.model(data, &pigs.mesh, pigs.picture.as_deref()).unwrap();
    let [r, g, b] = colour(&pig);
    assert!(r > g + 20 && r > b + 20, "{r} {g} {b}");
    assert_eq!((pig.pictures.len(), pig.materials.len()), (1, 1));
}

#[test]
fn donkeys_carry_everything() {
    let Some(data) = data() else { return };
    let (people, donkey) = (People::read(data).unwrap(), Donkey::read(data).unwrap());
    let bones = Skeleton::read(data, &donkey.model, donkey.scale).unwrap();
    assert!(bones.bone(&donkey.back).is_some());
    assert_eq!(donkey.meshes.len(), 4);
    donkey.meshes.iter().for_each(|m| drop(bones.model(data, m, None).unwrap()));
    let walk = |ware| donkey.moves(Doing::Walk, ware).unwrap();
    assert!(walk(None).ends_with("donkey_walk.gr2") && walk(Some("Anvil")) == walk(None));
    assert!(walk(Some("Wood")).ends_with("donkey_walk_log.gr2"));
    for ware in people.items().iter().map(|i| Some(&i.0[..])).chain([None]) {
        for doing in [Doing::Stand, Doing::Walk, Doing::Pickup, Doing::PutDown] {
            assert!(data.has(donkey.moves(doing, ware).unwrap()), "{ware:?}");
        }
    }
    assert!(donkey.pack("Wood").is_some_and(|f| data.has(f)) && donkey.pack("Stone").is_none());
}

#[test]
fn ships_of_all_peoples() {
    let Some(data) = data() else { return };
    let ships = Ships::read(data).unwrap();
    assert_eq!(ships.all.iter().map(|s| s.tribe).collect::<Vec<_>>(), Tribe::ALL);
    for load in [&ships.freight, &ships.expedition] {
        assert!(data.has(load.as_ref().unwrap()));
    }
    for ship in &ships.all {
        let bones = Skeleton::of_ship(data, &ship.model, ship.scale).unwrap();
        let model = bones.model(data, &ship.mesh, None).unwrap();
        let [low, high] = model.bounds().unwrap();
        println!("{:?} {low:?} {high:?}, {} bones", ship.tribe, bones.bones.len());
        assert!(high[2] - low[2] > high[0] - low[0] + 0.5 && high[1] > 6.0, "{ship:?}");
        assert_eq!(model.materials.iter().map(|m| m.owned).collect::<Vec<_>>(), [false, true]);
        for file in [&ship.stands, &ship.sails] {
            let clip = bones.clip(data, file, 10.0, true).unwrap();
            println!("  {file} {} s, moves {:.2}", clip.seconds, model.far(&clip).into_iter().fold(0.0, f32::max));
        }
        // Its frame: numbers without a gap
        let frame = data.look(&ship.frame).unwrap();
        let mut numbers: Vec<usize> = frame.meshes.iter().filter_map(|m| m.name.parse().ok()).collect();
        numbers.sort_unstable();
        assert_eq!(numbers, (0..47).collect::<Vec<_>>());
        let (frame, clip) = frames::of_ship(data, &ship.frame, ship.scale).unwrap();
        let [low, high] = frame.bounds().unwrap();
        println!("  frame {low:?} {high:?}, {:?}", frame.materials.iter().map(|m| m.colour_map.is_some()).collect::<Vec<_>>());
        assert!(clip.steps() == 47 && high[2] - low[2] > high[0] - low[0], "{low:?} {high:?}");
    }
}

#[test]
fn wares_lie_on_heaps() {
    let Some(data) = data() else { return };
    let (people, stacks) = (People::read(data).unwrap(), Stacks::read(data).unwrap());
    for (name, file) in people.items() {
        let size = data.look(file).unwrap().bounds().unwrap();
        let places: Vec<_> = (0..8).map(|i| stacks.place(name, i, 0, size).0).collect();
        // No two are in the same place, and none is far away
        assert!((0..8).all(|i| (0..i).all(|k| places[i] != places[k])), "{name} {places:?}");
        assert!(places.iter().all(|p| p[0].abs() < 3.5 && p[2].abs() < 6.5 && p[1] >= 0.0), "{name} {size:?} {places:?}");
    }
}

/// Planting and shovelling raise dust.
#[test]
fn work_raises_dust() {
    let Some(data) = data() else { return };
    let people = People::read(data).unwrap();
    let dusty: Vec<_> = people.jobs.iter().filter(|j| j.tribe == Tribe::Roman && !people.dust(Doing::Work(0), j, None).is_empty()).map(|j| &j.name[..]).collect();
    println!("{dusty:?}");
    let all: Vec<_> = people.jobs.iter().flat_map(|j| people.items().iter().flat_map(|i| people.dust(Doing::Work(0), j, Some(&i.0)))).collect();
    assert!(!all.is_empty());
    all.iter().for_each(|(_, name)| drop(data.effect(name).unwrap()));
}
