// SPDX-License-Identifier: GPL-3.0-or-later

//! Houses: which files show one, how its door opens, what it does while somebody works there, and
//! which animals are in its yard.

use wusel_model::{Affine, Alpha, Bone, Clip, Mesh, Model};

use crate::lists::{all, file, name, parse, text};
use crate::people::Tribe;
use crate::{Data, Error, Result};

/// Smoke or fire at a house at work.
#[derive(Clone, Debug, PartialEq)]
pub struct Burst {
    /// See [`Data::effect`]
    pub effect: String,
    /// Where it comes from
    pub bone: String,
    /// When it begins and how long it goes on, in the movement's own seconds; to the end if nothing is told
    pub from: f32,
    pub long: Option<f32>,
}

/// What a house does while somebody works in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Working {
    /// The movement; of some houses nothing moves in it
    pub file: String,
    pub bursts: Vec<Burst>,
    /// What is to be heard from when on, and how long
    pub sounds: Vec<(f32, String, Option<f32>)>,
}

/// Animals in the yard: the more, the better the house works.
#[derive(Clone, Debug, PartialEq)]
pub struct Yard {
    pub mesh: String,
    /// The file with their bones
    pub model: String,
    /// Their picture; the mesh may name one that isn't there
    pub picture: Option<String>,
    pub clip: String,
    /// The bones of the house at which they stand
    pub bones: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct House {
    pub tribe: Tribe,
    /// `Lumberjack`, `Mill`, `RuinSmall01` …
    pub name: String,
    pub mesh: String,
    /// While it is being built
    pub frame: Option<String>,
    /// Movements of its door
    pub open: Option<String>,
    pub close: Option<String>,
    pub working: Option<Working>,
    pub yard: Option<Yard>,
}

impl House {
    /// All of them, of all peoples.
    pub fn all(data: &Data) -> Result<Vec<House>> {
        let list = text(data, "settings/buildings.xml")?;
        let list = parse(&list)?;
        let number = |node: roxmltree::Node, name: &str| node.attribute(name)?.trim().parse::<f32>().ok();
        let house = |node: roxmltree::Node| {
            let full = name(node);
            let (tribe, name) = full.split_once('_')?;
            let part = |name: &str| node.children().find(|c| c.has_tag_name(name));
            let working = |of: roxmltree::Node| {
                let burst = |n: roxmltree::Node| {
                    let (effect, bone) = (n.attribute("name")?.trim().to_owned(), n.attribute("slot")?.trim().to_owned());
                    Some(Burst { effect, bone, from: number(n, "start").unwrap_or(0.0), long: number(n, "duration") })
                };
                let sound = |n: roxmltree::Node| Some((number(n, "start")?, n.attribute("name")?.trim().to_owned(), number(n, "duration")));
                Some(Working {
                    file: file(of, "file")?,
                    bursts: of.children().filter(|n| n.has_tag_name("Particle")).filter_map(burst).collect(),
                    sounds: of.children().filter(|n| n.has_tag_name("Sound")).filter_map(sound).collect(),
                })
            };
            let yard = |of: roxmltree::Node| {
                let many = number(of, "numModels")? as usize;
                let bones = (0..many).filter_map(|i| Some(of.attribute(&format!("boneLink{i}")[..])?.trim().to_owned()));
                Some(Yard { mesh: file(of, "mesh")?, model: file(of, "model")?, picture: file(of, "texture"), clip: file(of, "anim0")?, bones: bones.collect() })
            };
            Some(House {
                tribe: Tribe::ALL.into_iter().find(|t| t.name() == tribe)?,
                name: name.to_owned(),
                mesh: file(node, "mesh")?,
                frame: file(node, "frame"),
                open: part("DoorOpen").and_then(|n| file(n, "file")),
                close: part("DoorClose").and_then(|n| file(n, "file")),
                working: part("Working").and_then(working),
                yard: part("Production").and_then(yard),
            })
        };
        Ok(all(list.root(), "Building").filter_map(house).collect())
    }
}

/// What moves at a house: its doors, or its machines.
#[derive(Clone, Debug)]
pub struct Moves {
    /// Which mesh of [`Look::model`] it is
    pub mesh: usize,
    /// Only those that it hangs on
    pub bones: Vec<Bone>,
    /// First of all it as it is while nothing happens, a single pose; then for a door how it opens
    /// and how it closes, for machines how they work
    pub clips: Vec<Clip>,
}

/// A house taken apart into what stands still and what moves.
#[derive(Clone, Debug)]
pub struct Look {
    /// Its first mesh is what never moves, its second one the whole house
    pub model: Model,
    pub door: Option<Moves>,
    pub work: Option<Moves>,
    /// Where each of the bursts of its work comes from; those that have no place in the house are left out
    pub bursts: Vec<(Burst, [f32; 3])>,
    /// Where its animals stand and how they are turned
    pub yard: Vec<Affine>,
    /// The lowest and the highest corner of its walls and roof, without what stands around it
    pub ends: [[f32; 3]; 2],
}

/// What moves less than this stays where it is, in units.
const STILL: f32 = 0.05;

/// One mesh of all, without marks on the ground: the land itself is trodden there.
fn joined(data: &Data, file: &str) -> Result<(Model, [[f32; 3]; 2])> {
    let mut model = data.look(file)?;
    let blend = |m: usize| model.materials[m].alpha == Alpha::Blend;
    model.meshes.retain(|m| !m.parts.iter().any(|p| blend(p.material)));
    let walls = model.meshes.iter().find(|m| m.name.eq_ignore_ascii_case("House"));
    let walls = walls.map(|m| Model { meshes: vec![m.clone()], ..Model::default() });
    let ends = walls.as_ref().unwrap_or(&model).bounds().ok_or(Error::Damaged("a house of nothing"))?;
    model.part_holes();
    model.join();
    Ok((model, ends))
}

impl Look {
    /// Something at which nothing moves: a frame, a ruin.
    pub fn still(data: &Data, file: &str) -> Result<Look> {
        let (mut model, ends) = joined(data, file)?;
        model.meshes.iter_mut().for_each(|m| m.skin.clear());
        model.meshes.extend_from_within(..);
        Ok(Look { model, door: None, work: None, bursts: Vec::new(), yard: Vec::new(), ends })
    }
}

impl House {
    /// The house for the renderer, with `rate` poses for each second of its movements.
    pub fn look(&self, data: &Data, rate: f32) -> Result<Look> {
        let (mut model, ends) = joined(data, &self.mesh)?;
        let bones = model.bones.clone();
        let clip = |file: &Option<String>| -> Result<Option<Clip>> {
            let Some(file) = file.as_ref().filter(|_| !bones.is_empty()) else { return Ok(None) };
            let mut clip = data.clip(file, &bones, 1.0, rate, false)?;
            clip.seat(&bones, 0);
            Ok(Some(clip))
        };
        let door: Vec<Clip> = [clip(&self.open)?, clip(&self.close)?].into_iter().flatten().collect();
        let work = clip(&self.working.as_ref().map(|w| w.file.clone()))?;
        // Which of the bones move
        let moved = |clips: &[Clip]| {
            let mut moved = vec![false; bones.len()];
            for clip in clips {
                moved.iter_mut().zip(model.far(clip)).for_each(|(m, far)| *m |= far > STILL);
            }
            moved
        };
        let of_door = moved(&door);
        let of_work: Vec<bool> = moved(work.as_slice()).iter().zip(&of_door).map(|(work, door)| *work && !*door).collect();

        let whole = model.meshes.remove(0);
        let hangs = |three: &[u32], on: &[bool]| {
            let holds = three.iter().filter_map(|i| whole.skin.get(*i as usize));
            holds.flat_map(|h| h.bones.into_iter().zip(h.parts)).any(|(bone, part)| part > 0 && on.get(usize::from(bone)) == Some(&true))
        };
        let mut rest = whole.some(|three| !hangs(three, &of_door) && !hangs(three, &of_work));
        rest.skin.clear();
        let mut meshes = vec![rest, Mesh { skin: Vec::new(), ..whole.clone() }];
        let mut part = |on: &[bool], not: Option<&[bool]>, clips: Vec<Clip>| {
            let mut mesh = whole.some(|three| hangs(three, on) && !not.is_some_and(|n| hangs(three, n)));
            if mesh.indices.is_empty() {
                return None;
            }
            let mut held: Vec<usize> = mesh.skin.iter().flat_map(|h| h.bones.into_iter().zip(h.parts)).filter(|h| h.1 > 0).map(|h| h.0.into()).collect();
            held.sort_unstable();
            held.dedup();
            mesh.renumber(&held);
            meshes.push(mesh);
            let still = Clip { name: "still".into(), seconds: 0.0, bones: bones.len(), poses: bones.iter().map(|b| b.unbind.inverse().unwrap_or_default()).collect() };
            Some(Moves {
                mesh: meshes.len() - 1,
                clips: [still].iter().chain(&clips).map(|clip| clip.only(&held)).collect(),
                bones: held.iter().map(|b| Bone { parent: None, ..bones[*b].clone() }).collect(),
            })
        };
        // Where something is that hangs on a bone
        let at = |bone: &str, seconds: f32| {
            let bone = model.bone(bone)?;
            Some(work.as_ref().map_or_else(|| Clip::rest(&bones).at(bone, 0.0), |clip| clip.at(bone, seconds)))
        };
        let bursts = self.working.iter().flat_map(|w| &w.bursts);
        let bursts = bursts.filter_map(|b| Some((b.clone(), at(&b.bone, b.from)?.point([0.0; 3])))).collect();
        let yard = self.yard.iter().flat_map(|y| &y.bones).filter_map(|b| at(b, 0.0)).collect();
        let door = part(&of_door, None, door);
        let work = part(&of_work, Some(&of_door), work.clone().into_iter().collect());
        model.meshes = meshes;
        Ok(Look { model, door, work, bursts, yard, ends })
    }
}
