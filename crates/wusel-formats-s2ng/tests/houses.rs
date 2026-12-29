// SPDX-License-Identifier: GPL-3.0-or-later

//! Houses and smoke.

use wusel_formats_s2ng::frames;
use wusel_formats_s2ng::houses::House;
use wusel_model::Clip;

use crate::common::data;

/// Doors are closed and machines stand still in the mesh as it is in its file, so nothing has to be
/// moved while nothing happens; and all smoke has a place to come from.
#[test]
fn houses_stand_as_they_rest() {
    let Some(data) = data() else { return };
    let houses = House::all(data).unwrap();
    assert_eq!(houses.len(), 108);
    let (mut doors, mut works, mut lost) = (0, 0, Vec::new());
    for house in houses.iter().filter(|h| data.has(&h.mesh)) {
        let model = data.look(&house.mesh).unwrap();
        let named = format!("{} {}", house.tribe.name(), house.name);
        // (how far something of it is from its place)
        let off = |file: &str, step: fn(&Clip) -> usize| {
            let mut clip = data.clip(file, &model.bones, 1.0, 10.0, false).unwrap();
            clip.seat(&model.bones, 0);
            let one = Clip { poses: clip.pose(step(&clip)).to_vec(), seconds: 0.0, ..clip };
            model.far(&one).into_iter().fold(0.0, f32::max)
        };
        if let (Some(open), Some(close)) = (&house.open, &house.close) {
            let [ajar, wide, shut] = [off(open, |_| 0), off(open, Clip::steps), off(close, Clip::steps)];
            println!("{named}: {ajar:.2} {wide:.2} {shut:.2}");
            assert!(ajar.max(shut) < 0.25 && wide > 0.3, "{named}: {ajar} {wide} {shut}");
            doors += 1;
        }
        if let Some(working) = &house.working {
            // (only the logs of one sawmill lie elsewhere)
            let start = off(&working.file, |_| 0);
            assert!(start < 0.3 || named == "Chinese Sawmill", "{named} works from elsewhere: {start}");
            works += 1;
            let clip = data.clip(&working.file, &model.bones, 1.0, 5.0, false).unwrap();
            for burst in &working.bursts {
                data.effect(&burst.effect).unwrap();
                let Some(bone) = model.bone(&burst.bone) else {
                    lost.push(format!("{named} {} at {}", burst.effect, burst.bone));
                    continue;
                };
                let rest = Clip::rest(&model.bones).at(bone, 0.0).point([0.0; 3]);
                let far = (0..=clip.steps()).map(|s| {
                    let at = clip.pose(s)[bone].point([0.0; 3]);
                    (0..3).map(|i| (at[i] - rest[i]).powi(2)).sum::<f32>().sqrt()
                });
                let far = far.fold(0.0, f32::max);
                if far > 0.05 {
                    println!("{named}: {} at {} moves by {far:.2}", burst.effect, burst.bone);
                }
            }
        }
        for bone in house.yard.iter().flat_map(|y| &y.bones) {
            assert!(model.bone(bone).is_some(), "{named}: no {bone}");
        }
    }
    println!("{doors} doors, {works} at work, without a place: {lost:?}");
    assert!(doors > 70 && works > 50 && lost.len() < 6, "{doors} {works} {lost:?}");
}

/// Taken apart, nothing of a house gets lost, and all that moves hangs on bones of its own.
#[test]
fn houses_come_apart() {
    let Some(data) = data() else { return };
    let (mut doors, mut works) = (0, 0);
    for house in House::all(data).unwrap().iter().filter(|h| data.has(&h.mesh)) {
        let look = house.look(data, 12.0).unwrap();
        let named = format!("{} {}", house.tribe.name(), house.name);
        let many = |mesh: usize| look.model.meshes[mesh].indices.len() / 3;
        let moving: Vec<_> = look.door.iter().chain(&look.work).collect();
        assert_eq!(many(0) + moving.iter().map(|m| many(m.mesh)).sum::<usize>(), many(1), "{named}");
        for part in &moving {
            let mesh = &look.model.meshes[part.mesh];
            assert_eq!(mesh.skin.len(), mesh.vertices.len(), "{named}");
            assert!(mesh.skin.iter().all(|h| h.bones.iter().zip(h.parts).all(|(b, p)| p == 0 || usize::from(*b) < part.bones.len())), "{named}");
            assert!(part.clips.len() > 1 && part.clips.iter().all(|c| c.bones == part.bones.len()), "{named}");
        }
        let kilobytes: usize = moving.iter().flat_map(|m| &m.clips).map(|c| c.poses.len() * 48 / 1024).sum();
        println!(
            "{named}: {} still, door {:?}, work {:?} on {} bones, {kilobytes} kB, {} bursts, {} in the yard",
            many(0),
            look.door.as_ref().map(|m| many(m.mesh)),
            look.work.as_ref().map(|m| many(m.mesh)),
            look.work.as_ref().map_or(0, |m| m.bones.len()),
            look.bursts.len(),
            look.yard.len()
        );
        doors += usize::from(look.door.is_some());
        works += usize::from(look.work.is_some());
    }
    println!("{doors} doors, {works} with machines");
    assert!(doors > 70 && works > 15, "{doors} {works}");
}

/// Everything that is built has something of many pieces that stands there until then.
#[test]
fn frames_are_put_together() {
    let Some(data) = data() else { return };
    let mut all = 0;
    for house in House::all(data).unwrap().iter().filter(|h| data.has(&h.mesh)) {
        let named = format!("{} {}", house.tribe.name(), house.name);
        let Some(frame) = &house.frame else {
            println!("{named} has none");
            continue;
        };
        let (model, clip) = frames::of_house(data, frame).unwrap_or_else(|e| panic!("{named}: {e}"));
        let mesh = &model.meshes[0];
        let pictures = model.materials.iter().filter(|m| m.colour_map.is_none()).count();
        println!("{named}: {} pieces, {} triangles, {pictures} without a picture, {:.1?}", clip.bones, mesh.indices.len() / 3, model.bounds());
        assert!((4..200).contains(&clip.bones), "{named}");
        all += 1;
    }
    assert!(all > 60, "{all}");
}

/// Every effect of the game can be read, and none is odd.
#[test]
fn all_smoke_and_fire() {
    let Some(data) = data() else { return };
    let names: Vec<String> = data.names().into_iter().filter(|n| n.starts_with("scripts/effects/") && n.ends_with(".pfx")).map(str::to_owned).collect();
    assert!(names.len() > 30, "{names:?}");
    for name in names {
        let name = name.trim_start_matches("scripts/effects/").trim_end_matches(".pfx");
        let e = data.effect(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        println!("{name}: {} once {} life {:?} gap {:?} size {:?} {:?} lies {} frames {}", e.many, e.once, e.life, e.gap, e.size, e.lit, e.lies, e.frames);
        assert!(e.many > 0 && e.many < 500 && e.life.middle > 0.0 && e.size.middle > 0.0, "{e:?}");
        assert!(e.picture.iter().all(|p| (0.0..=1.0).contains(p)), "{e:?}");
    }
}
