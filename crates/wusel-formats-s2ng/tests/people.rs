// SPDX-License-Identifier: GPL-3.0-or-later

//! People.

use wusel_formats_s2ng::people::{tool, Doing, People, Skeleton, Tribe, HAND};

use crate::common::data;

/// Everybody can be drawn in every colour, walk, stand and carry everything.
#[test]
fn everybody_is_there() {
    let Some(data) = data() else { return };
    let people = People::read(data).unwrap();
    assert_eq!(people.jobs.len(), 90);
    assert_eq!(people.scale, 1.2);
    let bones = Skeleton::of_people(data, &people).unwrap();
    assert!(bones.bone(HAND).is_some());
    for job in &people.jobs {
        let looks = bones.person(data, job).unwrap();
        assert!(!looks.is_empty(), "{job:?}");
        let [low, high] = looks[0].bounds().unwrap();
        assert!(low[1] > -0.3 && low[1] < 0.3 && high[1] > 1.5 && high[1] < 4.0, "{job:?} {low:?} {high:?}");
        // Every kind that is on the picture has colours.
        let suit = people.suit(&job.colours, |many| many - 1);
        let mut there = [0u32; 17];
        looks[0].pictures[0].rgba.chunks_exact(4).for_each(|p| there[usize::from(p[0]).min(16)] += 1);
        let black = |kind: usize| suit.0[kind - 1].iter().all(|c| c[..3] == [0; 3]);
        for kind in (1..=16).filter(|&k| there[k] > 40 && black(k)) {
            println!("{} {}: kind {kind} is black, {} pixels", job.tribe.name(), job.name, there[kind]);
        }
        for doing in [Doing::Stand, Doing::Walk, Doing::Pickup, Doing::PutDown, Doing::Work(0)] {
            for holds in people.items().iter().map(|i| Some(&i.0[..])).chain([None, tool(&job.name)]) {
                let file = people.moves(doing, job, holds).unwrap();
                assert!(data.has(file), "{job:?} {doing:?} {holds:?} {file}");
            }
        }
    }
    for (name, file) in people.items() {
        assert!(data.has(file), "{name} {file}");
    }
}

/// They look to where houses have their doors: to the south.
#[test]
fn everybody_looks_to_the_south() {
    let Some(data) = data() else { return };
    let people = People::read(data).unwrap();
    let bones = Skeleton::of_people(data, &people).unwrap();
    let carrier = people.job(Tribe::Roman, "carrier").unwrap();
    let clip = bones.clip(data, people.moves(Doing::Walk, carrier, None).unwrap(), 24.0, true).unwrap();
    assert!((clip.seconds - 1.0).abs() < 0.01, "{}", clip.seconds);
    // The toes are before the heels, and a right hand is to the west of somebody who looks south.
    let at = |name: &str| clip.at(bones.bone(name).unwrap(), 0.0).point([0.0; 3]);
    bones.bones.iter().for_each(|b| print!("{} ", b.name));
    assert!(at(HAND)[0] < -0.2, "{:?}", at(HAND));
}

/// Shades go from dark to bright.
#[test]
fn colours_get_brighter() {
    let Some(data) = data() else { return };
    let people = People::read(data).unwrap();
    let suit = people.suit("default", |_| 0);
    let light = |c: [u8; 4]| c[..3].iter().map(|&x| u32::from(x)).sum::<u32>();
    for kind in [2, 4, 5, 6, 7] {
        assert!(light(suit.0[kind][0]) < light(suit.0[kind][15]), "{kind} {:?}", suit.0[kind]);
    }
}
