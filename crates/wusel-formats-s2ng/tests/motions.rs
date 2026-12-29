// SPDX-License-Identifier: GPL-3.0-or-later

//! What moves.

use wusel_formats_s2ng::{Model, motion::Motion};
use wusel_model::Clip;

use crate::common::data;

/// People are drawn that much larger than their files.
const PEOPLE: f32 = 1.2;

type Place = [f32; 3];

/// Where things are in the hands of people: movement, thing, then for some times where the grip
/// is and the thing's far and near end. x to the right of somebody who looks along -z.
const HANDS: [(&str, &str, [(f32, Place, Place, Place); 3]); 6] = [
    (
        "settler_walk_plank",
        "GO_Plank01",
        [
            (0.00, [0.330, 1.334, -0.096], [0.292, 1.209, -1.099], [0.262, 1.497, 0.959]),
            (0.25, [0.284, 1.417, -0.201], [0.158, 1.094, -1.151], [0.306, 1.781, 0.805]),
            (0.50, [0.202, 1.368, -0.272], [-0.155, 1.171, -1.197], [0.474, 1.603, 0.736]),
        ],
    ),
    (
        "settler_walk_pickaxe",
        "GO_Axe01",
        [
            (0.00, [0.278, 1.305, -0.180], [0.378, 1.384, -0.488], [0.100, 1.451, 0.363]),
            (0.25, [0.215, 1.426, -0.224], [0.246, 1.570, -0.524], [0.087, 1.445, 0.351]),
            (0.50, [0.174, 1.349, -0.360], [0.156, 1.439, -0.681], [0.175, 1.473, 0.215]),
        ],
    ),
    (
        "woodcutter_chop",
        "GO_Axe01",
        [
            (1.24, [0.062, 0.849, -0.964], [0.012, 0.686, -0.677], [0.064, 0.877, -1.552]),
            (2.88, [0.244, 0.899, -0.907], [0.032, 0.870, -0.651], [0.373, 1.056, -1.460]),
            (4.56, [0.243, 0.901, -0.907], [0.031, 0.872, -0.651], [0.371, 1.058, -1.461]),
        ],
    ),
    (
        "settler_walk_pickaxe",
        "GO_PickAxe01",
        [
            (0.00, [0.278, 1.305, -0.180], [0.388, 1.321, -0.529], [0.111, 1.387, 0.318]),
            (0.25, [0.215, 1.426, -0.224], [0.265, 1.517, -0.575], [0.107, 1.393, 0.295]),
            (0.50, [0.174, 1.349, -0.360], [0.158, 1.377, -0.725], [0.177, 1.411, 0.167]),
        ],
    ),
    (
        "stonecutter_crush",
        "GO_PickAxe01",
        [
            (1.56, [-0.259, 0.508, -0.685], [-0.146, 0.555, -0.340], [-0.511, 0.488, -1.153]),
            (4.08, [-0.242, 0.544, -0.752], [-0.156, 0.591, -0.399], [-0.455, 0.528, -1.239]),
            (6.84, [-0.233, 0.548, -0.651], [-0.126, 0.575, -0.301], [-0.476, 0.556, -1.123]),
        ],
    ),
    (
        "settler_walk_log",
        "GO_Log01",
        [
            (0.00, [0.390, 1.399, -0.155], [0.590, 1.350, -1.143], [0.132, 1.469, 0.849]),
            (0.25, [0.347, 1.479, -0.273], [0.434, 1.215, -1.243], [0.203, 1.768, 0.715]),
            (0.50, [0.251, 1.429, -0.355], [0.126, 1.307, -1.349], [0.324, 1.572, 0.672]),
        ],
    ),
];

#[test]
fn things_are_in_the_hands() {
    let Some(data) = data() else { return };
    let mut bones = data.bones("character/models/settler_model.GR2").unwrap();
    assert_eq!(bones.len(), 46);
    for bone in &mut bones {
        [bone.rest, bone.unbind] = [bone.rest, bone.unbind].map(|a| a.larger(PEOPLE));
    }
    let hand = bones.iter().position(|b| b.name == "SLOT_HandR").unwrap();
    let mut worst = 0f32;
    let mut check = |what: &str, found: Place, expected: Place| {
        let off = (0..3).map(|i| (found[i] - expected[i]).abs()).fold(0.0, f32::max);
        assert!(off < 0.005, "{what}: {found:.3?} instead of {expected:.3?}");
        worst = worst.max(off);
    };
    check("at rest", Clip::rest(&bones).at(hand, 0.0).point([0.0; 3]), [0.932, 1.270, 0.026]);
    for (motion, item, times) in HANDS {
        let round = motion.contains("walk");
        // (so that all these times are poses, not between two)
        let clip = data.clip(&format!("character/animations/{motion}.gr2"), &bones, PEOPLE, 100.0, round).unwrap();
        let [low, high] = Model::parse(&data.read(&format!("items/{item}.gr2")).unwrap()).unwrap().bounds().unwrap();
        let end = |z: f32| [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0, z];
        for (time, grip, far, near) in times {
            let at = clip.at(hand, time);
            let what = |part| format!("{motion} {item} {time} {part}");
            check(&what("grip"), at.point([0.0; 3]), grip);
            check(&what("far end"), at.point(end(low[2])), far);
            check(&what("near end"), at.point(end(high[2])), near);
        }
    }
    println!("at most {worst:.4} off");
}

/// Every bone of every movement stays whole and near its model.
#[test]
fn reads_all_motions() {
    let Some(data) = data() else { return };
    let names = data.names();
    let names: Vec<&str> = names.into_iter().filter(|n| n.ends_with(".gr2")).collect();
    let people = data.bones("character/models/settler_model.GR2").unwrap();
    let count = |names: &[&str]| {
        let mut found = [0; 3];
        for name in names {
            for motion in Motion::parse(&data.read(name).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}")) {
                found[0] += 1;
                found[1] += motion.groups.iter().map(|g| g.1.len()).sum::<usize>();
                assert!(motion.seconds > 0.0 && motion.step > 0.0, "{name}: {} s", motion.seconds);
                if !name.starts_with("character/animations/") {
                    continue;
                }
                let clip = motion.clip(&people, 1.0, 4.0, name.contains("walk"));
                for (i, at) in clip.poses.iter().enumerate() {
                    let place = at.point([0.0; 3]);
                    // The baker goes to the oven, and the hunter lets go of the spear
                    let bone = &people[i % clip.bones].name;
                    let flies = name.contains("hunter") && bone.starts_with("SLOT");
                    let far = if name.contains("/work_") { 8.0 } else { 3.0 };
                    assert!(flies || place.iter().all(|x| x.abs() < far), "{name}: {bone} at {place:?}");
                    let long = at.direction([0.0, 1.0, 0.0]).iter().map(|x| x * x).sum::<f32>();
                    assert!((0.98..1.02).contains(&long), "{name}: bone {} is stretched {long}", i % clip.bones);
                }
                found[2] += 1;
            }
        }
        found
    };
    let found = std::thread::scope(|scope| {
        let parts = names.chunks(names.len().div_ceil(8));
        let parts: Vec<_> = parts.map(|part| scope.spawn(|| count(part))).collect();
        parts.into_iter().map(|part| part.join().unwrap()).fold([0; 3], |a, b| std::array::from_fn(|i| a[i] + b[i]))
    });
    assert_eq!(found[0], 376);
    println!("{found:?}");
}

/// At rest everything is where its file has it, and doors and saws turn about their own bones.
#[test]
fn houses_stand_as_before() {
    let Some(data) = data() else { return };
    for name in ["buildings/PB_R_Sawmill01", "buildings/PB_R_Mill01", "buildings/PB_N_Woodcutterhut01"] {
        let model = data.look(&format!("{name}.gr2")).unwrap();
        let rest = Clip::rest(&model.bones);
        for (i, mesh) in model.meshes.iter().enumerate() {
            for (was, is) in mesh.vertices.iter().zip(model.posed(i, rest.pose(0))) {
                let off = (0..3).map(|i| (was.place[i] - is[i]).abs()).fold(0.0, f32::max);
                assert!(off < 0.01, "{name} {}: {:?} became {is:?}", mesh.name, was.place);
            }
        }
    }
}
