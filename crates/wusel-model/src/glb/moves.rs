// SPDX-License-Identifier: GPL-3.0-or-later

//! What moves in a `.glb` file: nodes that are bones, meshes that hang on them, and movements. The meshes come out
//! as they stand while nothing happens, whatever the file says about the places its numbers are for.

use std::collections::HashMap;

use serde_json::Value;

use super::{DAMAGED, Glb, Matrix, ONE, Turn, after, index, parts, put};
use crate::{Affine, Bone, Clip, Error, Hold, Model, Result};

/// A corner tells its bones with a byte each, and one number is for what they hold.
const MOST_BONES: usize = 255;
/// Of all movements of a file: 50 MB.
const MOST_POSES: usize = 1 << 20;
/// Poses a second: as many as the file has, but not fewer or more than these.
const RATES: [f32; 2] = [15.0, 30.0];

/// Which nodes are bones: those that corners hang on or that some movement moves, and all above them.
#[derive(Default)]
pub struct Bones {
    /// By the number of the node
    wanted: Vec<bool>,
    /// Which bone a node is
    numbers: HashMap<usize, usize>,
    /// Which node a bone is, and where it is while nothing happens
    nodes: Vec<(usize, Matrix)>,
    /// Which mesh of the model hangs on bones, and the mesh and the skin in the file
    pub skinned: Vec<(usize, Value, Value)>,
}

impl Bones {
    pub fn is(&self, node: usize) -> bool {
        self.wanted.get(node) == Some(&true)
    }

    /// `own` and `whole`: where it is in the node above it, and in the model.
    pub fn add(&mut self, number: usize, node: &Value, (own, whole): (Matrix, Matrix), parent: Option<usize>, model: &mut Model) -> Result<usize> {
        let bone = model.bones.len();
        if bone == MOST_BONES {
            return Err(Error::Unknown("more than 255 bones".into()));
        }
        if self.numbers.insert(number, bone).is_some() {
            return Err(Error::Damaged("nodes within themselves"));
        }
        self.nodes.push((number, whole));
        let unbind = affine(&whole).inverse().ok_or(Error::Damaged("a bone without a size"))?;
        let name = node["name"].as_str().unwrap_or("").into();
        model.bones.push(Bone { name, parent, rest: affine(&own), unbind });
        Ok(bone)
    }
}

/// What a mesh hangs on.
pub enum Skin {
    /// All of it on one bone, or on none
    Whole(Turn, Option<usize>),
    /// Each corner on some of these: a bone, and where that takes the mesh while nothing happens
    Joints(Vec<(u8, Matrix)>),
}

impl Skin {
    pub fn one(place: Matrix, on: Option<usize>) -> Skin {
        Skin::Whole(Turn::new(place), on)
    }

    pub fn is_mirrored(&self) -> bool {
        matches!(self, Skin::Whole(turn, _) if turn.mirrored)
    }
}

fn affine(m: &Matrix) -> Affine {
    Affine(std::array::from_fn(|row| std::array::from_fn(|column| m[column][row])))
}

/// How something of a bone changes: its place, its turn or its size.
struct Track {
    times: Vec<f32>,
    values: Vec<[f32; 4]>,
    /// Not little by little
    jumps: bool,
    turns: bool,
}

impl Track {
    fn at(&self, time: f32) -> [f32; 4] {
        let next = self.times.partition_point(|t| *t <= time);
        let Some(from) = next.checked_sub(1) else { return self.values[0] };
        let a = self.values[from];
        if next == self.times.len() || self.jumps {
            return a;
        }
        let part = (time - self.times[from]) / (self.times[next] - self.times[from]);
        let mut b = self.values[next];
        let mut much = [1.0 - part, part];
        if self.turns {
            // The same turn has two numbers: take the nearer one, and go there with the same speed all the way
            let mut near: f32 = a.iter().zip(b).map(|(a, b)| a * b).sum();
            if near < 0.0 {
                (near, b) = (-near, b.map(|n| -n));
            }
            let angle = near.min(1.0).acos();
            if angle > 1e-3 {
                much = much.map(|m| (m * angle).sin() / angle.sin());
            }
        }
        std::array::from_fn(|i| a[i] * much[0] + b[i] * much[1])
    }
}

impl Glb<'_> {
    pub(super) fn bones(&self) -> Result<Bones> {
        let nodes = self.list("nodes");
        let mut above = vec![None; nodes.len()];
        for (i, node) in nodes.iter().enumerate() {
            for child in node["children"].as_array().into_iter().flatten() {
                *index(child).and_then(|c| above.get_mut(c)).ok_or(DAMAGED)? = Some(i);
            }
        }
        let joints = self.list("skins").iter().filter_map(|s| s["joints"].as_array()).flatten();
        let moved = self.list("animations").iter().filter_map(|a| a["channels"].as_array()).flatten();
        let mut wanted = vec![false; nodes.len()];
        for node in joints.chain(moved.map(|channel| &channel["target"]["node"])) {
            let mut next = index(node);
            while let Some(node) = next.filter(|n| wanted.get(*n) == Some(&false)) {
                wanted[node] = true;
                next = above[node];
            }
        }
        Ok(Bones { wanted, ..Bones::default() })
    }

    pub(super) fn skin(&self, of: &Value, bones: &Bones) -> Result<Skin> {
        let of = index(of).and_then(|i| self.list("skins").get(i)).ok_or(DAMAGED)?;
        let joints = of["joints"].as_array().ok_or(DAMAGED)?;
        let mut backs = vec![ONE; joints.len()];
        if !of["inverseBindMatrices"].is_null() {
            let rows = self.rows::<16>(&of["inverseBindMatrices"], 0.0)?;
            backs = rows.iter().map(|m| std::array::from_fn(|c| std::array::from_fn(|r| m[c * 4 + r]))).collect();
        }
        if backs.len() < joints.len() || backs.iter().any(|m| m.map(|column| column[3]) != [0.0, 0.0, 0.0, 1.0]) {
            return Err(DAMAGED);
        }
        let joints = joints.iter().zip(backs).map(|(joint, back)| {
            let bone = *index(joint).and_then(|node| bones.numbers.get(&node)).ok_or(DAMAGED)?;
            let place = after(bones.nodes[bone].1, back);
            if Turn::new(place).mirrored {
                return Err(Error::Unknown("a skin that mirrors".into()));
            }
            Ok((bone as u8, place))
        });
        Ok(Skin::Joints(joints.collect::<Result<_>>()?))
    }

    /// What so many corners hang on (nothing if they never move), and where they come: one [`Turn`] for each, or
    /// one for all.
    pub(super) fn corners(&self, has: &Value, skin: &Skin, many: usize) -> Result<(Vec<Hold>, Vec<Turn>)> {
        let places = match skin {
            Skin::Whole(turn, on) => {
                let holds = on.map(|bone| vec![Hold { bones: [bone as u8, 0, 0, 0], ..Hold::default() }; many]);
                return Ok((holds.unwrap_or_default(), vec![turn.clone()]));
            }
            Skin::Joints(places) => places,
        };
        if !has["JOINTS_1"].is_null() {
            return Err(Error::Unknown("more than four bones at a corner".into()));
        }
        let (joints, parts) = (self.rows::<4>(&has["JOINTS_0"], 0.0)?, self.rows::<4>(&has["WEIGHTS_0"], 0.0)?);
        if joints.len() != many || parts.len() != many {
            return Err(DAMAGED);
        }
        let corner = |(joints, parts): (&[f32; 4], [f32; 4])| {
            let all: f32 = parts.iter().sum();
            if !all.is_finite() || all <= 0.0 || parts.iter().any(|p| *p < 0.0) {
                return Err(Error::Damaged("a corner that hangs on nothing"));
            }
            let mut hold = Hold { bones: [0; 4], parts: [0; 4] };
            let mut place = [[0.0; 4]; 4];
            for (i, part) in parts.map(|p| p / all).into_iter().enumerate().filter(|p| p.1 > 0.0) {
                let (bone, takes) = places.get(joints[i] as usize).ok_or(DAMAGED)?;
                (hold.bones[i], hold.parts[i]) = (*bone, (part * 255.0).round() as u8);
                place = std::array::from_fn(|c| std::array::from_fn(|r| place[c][r] + takes[c][r] * part));
            }
            // What is lost by rounding goes to the largest
            let most = (0..4).max_by_key(|i| hold.parts[*i]).unwrap_or(0);
            let others: u8 = (0..4).filter(|i| *i != most).map(|i| hold.parts[i]).sum();
            hold.parts[most] = 255 - others;
            Ok((hold, Turn::new(place)))
        };
        let corners: Vec<(Hold, Turn)> = joints.iter().zip(parts).map(corner).collect::<Result<_>>()?;
        Ok(corners.into_iter().unzip())
    }

    pub(super) fn clips(&self, model: &Model, bones: &Bones) -> Result<Vec<Clip>> {
        let mut left = MOST_POSES;
        self.list("animations").iter().map(|of| self.clip(of, model, bones, &mut left)).collect()
    }

    fn clip(&self, of: &Value, model: &Model, bones: &Bones, left: &mut usize) -> Result<Clip> {
        let mut tracks: Vec<[Option<Track>; 3]> = model.bones.iter().map(|_| [None, None, None]).collect();
        let [mut seconds, mut rate] = [0.0f32; 2];
        for channel in of["channels"].as_array().into_iter().flatten() {
            let target = &channel["target"];
            // (nodes that are not in this scene)
            let Some(bone) = index(&target["node"]).and_then(|node| bones.numbers.get(&node)) else { continue };
            let which = match target["path"].as_str() {
                Some("translation") => 0,
                Some("rotation") => 1,
                Some("scale") => 2,
                _ => return Err(Error::Unknown("shapes that change".into())),
            };
            if !self.list("nodes")[bones.nodes[*bone].0]["matrix"].is_null() {
                return Err(Error::Damaged("a movement of what cannot move"));
            }
            let sampler = index(&channel["sampler"]).and_then(|i| of["samplers"].get(i)).ok_or(DAMAGED)?;
            let track = self.track(sampler, which == 1)?;
            let end = track.times[track.times.len() - 1];
            seconds = seconds.max(end);
            if end > 0.0 {
                rate = rate.max((track.times.len() - 1) as f32 / end);
            }
            tracks[*bone][which] = Some(track);
        }
        let rate = rate.clamp(RATES[0], RATES[1]);
        let poses = (f64::from(seconds) * f64::from(rate) + 2.0) * model.bones.len() as f64;
        *left = left.checked_sub(poses as usize).ok_or(Error::Damaged("too many movements"))?;
        let nodes = self.list("nodes");
        Ok(Clip::new(of["name"].as_str().unwrap_or(""), &model.bones, seconds, rate, |bone, time| {
            let [place, turn, size] = &tracks[bone];
            if place.is_none() && turn.is_none() && size.is_none() {
                return model.bones[bone].rest;
            }
            let rest = parts(&nodes[bones.nodes[bone].0]);
            let three = |track: &Option<Track>, rest| track.as_ref().map_or(rest, |t| t.at(time)[..3].try_into().unwrap_or(rest));
            let turn = turn.as_ref().map_or(rest.1, |t| t.at(time));
            affine(&put(three(place, rest.0), turn, three(size, rest.2)))
        }))
    }

    fn track(&self, sampler: &Value, turns: bool) -> Result<Track> {
        let jumps = match sampler["interpolation"].as_str() {
            None | Some("LINEAR") => false,
            Some("STEP") => true,
            Some(other) => return Err(Error::Unknown(format!("{other} movements"))),
        };
        let times: Vec<f32> = self.rows::<1>(&sampler["input"], 0.0)?.into_iter().map(|[t]| t).collect();
        let values = self.rows::<4>(&sampler["output"], 0.0)?;
        let forward = times.windows(2).all(|t| t[0] <= t[1]) && times.iter().all(|t| t.is_finite() && *t >= 0.0);
        if times.is_empty() || times.len() != values.len() || !forward {
            return Err(DAMAGED);
        }
        Ok(Track { times, values, jumps, turns })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::{moving, read, tests::glb};
    use super::*;

    /// A file that grows: numbers, and what they are.
    #[derive(Default)]
    struct File {
        data: Vec<u8>,
        views: Vec<Value>,
        accessors: Vec<Value>,
    }

    impl File {
        fn put(&mut self, bytes: Vec<u8>, component: u32, kind: &str, many: usize) -> usize {
            self.views.push(json!({"buffer": 0, "byteOffset": self.data.len(), "byteLength": bytes.len()}));
            let bytes_each = component == 5121;
            self.accessors.push(json!({"bufferView": self.views.len() - 1, "componentType": component, "type": kind, "count": many, "normalized": bytes_each}));
            self.data.extend(bytes);
            self.data.resize(self.data.len().next_multiple_of(4), 0);
            self.accessors.len() - 1
        }

        fn floats<const N: usize>(&mut self, kind: &str, rows: &[[f32; N]]) -> usize {
            self.put(rows.iter().flatten().flat_map(|n| n.to_le_bytes()).collect(), 5126, kind, rows.len())
        }
    }

    const QUARTER: [f32; 4] = [0.0, 0.0, std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2];

    /// An arm along x, all of it twice as large and 10 up: an upper part from 0 to 1 and a lower one from there to
    /// 2, which bends up in a second; and a ring that hangs on the lower one.
    fn arm(change: impl Fn(&mut Value)) -> Vec<u8> {
        let mut file = File::default();
        let places = file.floats("VEC3", &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
        let normals = file.floats("VEC3", &[[0.0, 1.0, 0.0]; 3]);
        // (as numbers of the skin, whose first joint is the lower part)
        let joints: Vec<u8> = vec![1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
        file.data.resize(file.data.len().next_multiple_of(4), 0);
        let joints = file.put(joints, 5121, "VEC4", 3);
        file.accessors[joints]["normalized"] = json!(false);
        let weights = file.put(vec![200, 0, 0, 0, 100, 100, 0, 0, 255, 0, 0, 0], 5121, "VEC4", 3);
        let back = |x: f32| [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -x, 0.0, 0.0, 1.0];
        let backs = file.floats("MAT4", &[back(1.0), back(0.0)]);
        let times = file.floats("SCALAR", &[[0.0], [1.0]]);
        // (the end by its other number: the way there is short all the same)
        let turns = file.floats("VEC4", &[[0.0, 0.0, 0.0, 1.0], QUARTER.map(|n| -n)]);
        let has = json!({"POSITION": places, "NORMAL": normals});
        let mut skinned = has.clone();
        (skinned["JOINTS_0"], skinned["WEIGHTS_0"]) = (json!(joints), json!(weights));
        let mut all = json!({
            "scenes": [{"nodes": [0, 4]}],
            "nodes": [
                // The mesh comes before its bones, and where its node is does not matter
                {"mesh": 0, "skin": 0, "translation": [50, 50, 50]},
                {"name": "lower", "translation": [1, 0, 0], "children": [3]},
                {"name": "upper", "children": [1]},
                {"mesh": 1, "translation": [0.5, 0, 0]},
                {"name": "all", "translation": [0, 10, 0], "scale": [2, 2, 2], "children": [2]},
            ],
            "meshes": [{"name": "arm", "primitives": [{"attributes": skinned}]}, {"name": "ring", "primitives": [{"attributes": has}]}],
            "skins": [{"joints": [1, 2], "inverseBindMatrices": backs}],
            "animations": [{"name": "bend", "samplers": [{"input": times, "output": turns}], "channels": [{"sampler": 0, "target": {"node": 1, "path": "rotation"}}]}],
            "bufferViews": file.views,
            "accessors": file.accessors,
        });
        change(&mut all);
        glb(&all.to_string(), &file.data)
    }

    fn near(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4)
    }

    #[test]
    fn an_arm_that_bends() {
        let (model, clips) = moving(&arm(|_| ())).unwrap();
        let names: Vec<(&str, Option<usize>)> = model.bones.iter().map(|b| (&b.name[..], b.parent)).collect();
        assert_eq!(names, [("all", None), ("upper", Some(0)), ("lower", Some(1))]);
        // As it stands: twice as large, 10 up
        let upper = &model.meshes[0];
        assert!(near(upper.vertices[2].place, [4.0, 10.0, 0.0]), "{:?}", upper.vertices[2]);
        assert_eq!(upper.vertices[2].normal, [0.0, 1.0, 0.0]);
        let holds: Vec<_> = upper.skin.iter().map(|h| (h.bones, h.parts)).collect();
        assert_eq!(holds[0], ([1, 0, 0, 0], [255, 0, 0, 0]));
        assert_eq!((holds[1].0, holds[1].1.iter().map(|p| u32::from(*p)).sum::<u32>()), ([1, 2, 0, 0], 255));
        assert_eq!(holds[2], ([2, 0, 0, 0], [255, 0, 0, 0]));
        // It bends at the elbow, which stays where it is
        let [clip] = &clips[..] else { panic!("{} movements", clips.len()) };
        assert_eq!((&clip.name[..], clip.seconds, clip.steps()), ("bend", 1.0, 15));
        assert_eq!(model.posed(0, clip.pose(0)).len(), 3);
        assert!(model.posed(0, clip.pose(0)).iter().zip(&upper.vertices).all(|(p, v)| near(*p, v.place)));
        let bent = model.posed(0, clip.pose(15));
        assert!(near(bent[1], [2.0, 10.0, 0.0]) && near(bent[2], [2.0, 12.0, 0.0]), "{bent:?}");
        // A third of the way is a third of the angle
        let [x, y, _] = model.posed(0, clip.pose(5))[2];
        assert!(((y - 10.0).atan2(x - 2.0).to_degrees() - 30.0).abs() < 0.01, "{x} {y}");
        // What hangs on the arm goes along
        assert!(near(model.meshes[1].vertices[0].place, [3.0, 10.0, 0.0]));
        assert!(near(model.posed(1, clip.pose(15))[0], [2.0, 11.0, 0.0]));
        assert_eq!(read(&arm(|_| ())).unwrap().bones, model.bones);
    }

    #[test]
    fn jumps_from_one_to_the_next() {
        let (model, clips) = moving(&arm(|all| all["animations"][0]["samplers"][0]["interpolation"] = json!("STEP"))).unwrap();
        assert!(near(model.posed(0, clips[0].pose(14))[2], [4.0, 10.0, 0.0]));
        assert!(near(model.posed(0, clips[0].pose(15))[2], [2.0, 12.0, 0.0]));
    }

    #[test]
    fn files_that_ask_for_too_much() {
        let error = |change: &dyn Fn(&mut Value)| moving(&arm(change)).err().map_or("none".into(), |e| e.to_string());
        assert_eq!(error(&|all| all["animations"][0]["samplers"][0]["interpolation"] = json!("CUBICSPLINE")), "the model needs CUBICSPLINE movements");
        assert_eq!(error(&|all| all["animations"][0]["channels"][0]["target"]["path"] = json!("weights")), "the model needs shapes that change");
        assert_eq!(error(&|all| all["skins"][0]["joints"] = json!([1, 9])), "damaged model: something is missing");
        assert_eq!(error(&|all| all["skins"][0]["joints"] = json!([1])), "damaged model: something is missing");
        assert_eq!(error(&|all| all["nodes"][2]["scale"] = json!([1, 0, 1])), "damaged model: a bone without a size");
        assert_eq!(error(&|all| all["nodes"][4]["scale"] = json!([-2, 2, 2])), "the model needs a skin that mirrors");
        // A corner of no bone at all
        assert_eq!(error(&|all| all["accessors"][3]["byteOffset"] = json!(1)), "damaged model: something is missing");
        // A bone above itself, and one named by two others
        assert_eq!(error(&|all| all["nodes"][1]["children"] = json!([2])), "damaged model: nodes within themselves");
        assert_eq!(error(&|all| all["nodes"][4]["children"] = json!([2, 1])), "damaged model: nodes within themselves");
        // More bones than a corner has numbers for: a chain would be too deep, so they are side by side
        let many = |all: &mut Value| {
            let nodes = all["nodes"].as_array_mut().unwrap();
            nodes.extend((0..300).map(|i| json!({"translation": [i, 0, 0]})));
            nodes[2]["children"] = json!([1].into_iter().chain(5..305).collect::<Vec<_>>());
            all["skins"].as_array_mut().unwrap().push(json!({"joints": (5..305).collect::<Vec<_>>()}));
        };
        assert_eq!(error(&many), "the model needs more than 255 bones");
    }

    /// A movement of a hundred years, in a file of a few bytes.
    #[test]
    fn movements_without_an_end() {
        let mut file = File::default();
        let times = file.floats("SCALAR", &[[0.0], [3e9]]);
        let places = file.floats("VEC3", &[[0.0; 3], [1.0; 3]]);
        let json = json!({
            "scenes": [{"nodes": [0]}], "nodes": [{}], "bufferViews": file.views, "accessors": file.accessors,
            "animations": [{"samplers": [{"input": times, "output": places}], "channels": [{"sampler": 0, "target": {"node": 0, "path": "translation"}}]}],
        });
        let error = moving(&glb(&json.to_string(), &file.data)).unwrap_err();
        assert_eq!(error.to_string(), "damaged model: too many movements");
    }
}
