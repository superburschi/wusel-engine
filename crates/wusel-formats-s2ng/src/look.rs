// SPDX-License-Identifier: GPL-3.0-or-later

//! The game's models as the renderer takes them: with their pictures, and with surfaces that
//! the files of that time know nothing about (matt, nothing metallic).

use std::collections::HashMap;

use wusel_model as out;
use wusel_model::{Alpha, Bone, Hold};

use crate::model::{Group, Material, Mesh, Vertex};
use crate::data::plain;
use crate::{Data, Model, Result};

/// Alpha of the game's pictures below which there is a hole.
const HOLE: u8 = 128;

impl Data {
    /// The model with this path from `data`, with all its pictures. A picture that is missing
    /// leaves its part grey.
    pub fn look(&self, name: &str) -> Result<out::Model> {
        let model = Model::parse(&self.read(name)?)?;
        let bones = model.bones();
        Ok(self.look_with(name, &model, bones, None))
    }

    /// The same with the bones of another file (all people have those of one), and all over with
    /// another picture than those the file names, if there is one.
    pub fn look_on(&self, name: &str, bones: &[Bone], picture: Option<&str>) -> Result<out::Model> {
        let model = Model::parse(&self.read(name)?)?;
        Ok(self.look_with(name, &model, bones.to_vec(), picture))
    }

    fn look_with(&self, name: &str, model: &Model, bones: Vec<Bone>, all_over: Option<&str>) -> out::Model {
        let model_of = out::Model { bones, ..out::Model::default() };
        let mut look = Look { data: self, name, all_over, model: model_of, pictures: HashMap::new() };
        for mesh in &model.meshes {
            let parts = mesh.groups.iter().map(|g| look.part(mesh, g)).collect();
            look.model.meshes.push(out::Mesh {
                name: mesh.name.trim().into(),
                vertices: mesh.vertices.iter().map(vertex).collect(),
                skin: skin(mesh, &look.model.bones),
                indices: mesh.indices.clone(),
                parts,
            });
        }
        if FLAGS.iter().any(|f| plain(name).starts_with(f)) {
            flutter(&mut look.model);
        }
        look.model
    }
}

const FLAGS: [&str; 3] = ["map/objects/flag.", "buildings/militaryflag1.", "buildings/militaryflag2."];

/// Makes the cloth move in the wind: the more, the farther it is from its pole.
fn flutter(flag: &mut out::Model) {
    flag.materials.iter_mut().for_each(|m| m.sway = 1.0);
    for v in flag.meshes.iter_mut().flat_map(|m| &mut m.vertices) {
        let [x, _, z] = v.place;
        v.uv2 = [0.0, 0.18 * (x * x + z * z - 0.02).clamp(0.0, 1.0)];
    }
}

/// What the corners hang on, or nothing when they hang on none of these bones.
fn skin(mesh: &Mesh, bones: &[Bone]) -> Vec<Hold> {
    let number = |name: &String| bones.iter().position(|b| b.name == *name).filter(|i| *i < 256);
    let numbers: Vec<Option<usize>> = mesh.bones.iter().map(number).collect();
    if numbers.iter().all(Option::is_none) {
        return Vec::new();
    }
    let hold = |v: &Vertex| {
        // The fourth part is what the others leave
        let mut parts = v.weights;
        parts[3] = (1.0 - parts[0] - parts[1] - parts[2]).max(0.0);
        let mut hold = Hold { bones: [0; 4], parts: [0; 4] };
        let mut left = 255;
        for i in 0..4 {
            let bone = numbers.get(usize::from(v.bones[i])).copied().flatten();
            let part = ((parts[i] * 255.0).round() as i32).clamp(0, left);
            if let (Some(bone), 1..) = (bone, part) {
                (hold.bones[i], hold.parts[i]) = (bone as u8, part as u8);
                left -= part;
            }
        }
        // (rounding, and bones that are not there)
        let most = (0..4).max_by_key(|i| hold.parts[*i]).unwrap_or(0);
        hold.parts[most] += left as u8;
        hold
    };
    mesh.vertices.iter().map(hold).collect()
}

struct Look<'a> {
    data: &'a Data,
    name: &'a str,
    /// This picture instead of all others
    all_over: Option<&'a str>,
    model: out::Model,
    /// By name: the number in the model, and what its alpha says
    pictures: HashMap<String, Option<(usize, Clear)>>,
}

/// What a picture's alpha looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Clear {
    Nowhere,
    Somewhere,
    /// It says how much of the owner's colour is there
    Owned,
}

/// Where a picture has the colour of the owner.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Owner {
    /// Where it is clear: flags, border stones
    Clear,
    /// Where it isn't, and as bright as it is there: sails
    Full,
}

impl Owner {
    fn of(model: &str, picture: &str) -> Option<Owner> {
        const BORDER: [&str; 2] = ["map/objects/limes.", "map/objects/buoy."];
        let [model, picture] = [model, picture].map(plain);
        match () {
            _ if FLAGS.iter().chain(&BORDER).any(|o| model.starts_with(o)) => Some(Owner::Clear),
            _ if model.starts_with("ships/") && picture.ends_with("pc.dds") => Some(Owner::Full),
            _ => None,
        }
    }

    /// As [`out::Material::owned`] wants it.
    fn paint(self, rgba: &mut [u8]) {
        for pixel in rgba.chunks_exact_mut(4) {
            let alpha = f32::from(pixel[3]) / 255.0;
            let bright = (0.299 * f32::from(pixel[0]) + 0.587 * f32::from(pixel[1]) + 0.114 * f32::from(pixel[2])) / 255.0;
            // (colours are those of a screen, how much is not)
            let (own, owner) = match self {
                Owner::Clear => (alpha, 1.0 - alpha),
                Owner::Full => (1.0 - alpha, bright.powf(2.2) * alpha),
            };
            (0..3).for_each(|i| pixel[i] = (f32::from(pixel[i]) * own).round() as u8);
            pixel[3] = (owner * 255.0).round() as u8;
        }
    }
}

impl Look<'_> {
    fn part(&mut self, mesh: &Mesh, group: &Group) -> out::Part {
        let Material { name, texture, light_map } = &group.material;
        let colour = texture.as_ref().and_then(|t| self.picture(t));
        let shade = light_map.as_ref().and_then(|t| self.picture(t));
        let alpha = match colour {
            // Marks of the house on the ground
            _ if mesh.name.eq_ignore_ascii_case("ground") => Alpha::Blend,
            Some((_, Clear::Somewhere)) => Alpha::Cut(f32::from(HOLE) / 255.0),
            _ => Alpha::Solid,
        };
        let owned = matches!(colour, Some((_, Clear::Owned)));
        let map = |second| move |(picture, _)| out::Map { picture, second };
        let material = out::Material {
            name: name.clone(),
            colour: if colour.is_some() { [1.0; 4] } else { [0.5, 0.5, 0.5, 1.0] },
            colour_map: colour.map(map(false)),
            shade_map: shade.map(map(true)),
            alpha,
            owned,
            ..out::Material::default()
        };
        let materials = &mut self.model.materials;
        let known = materials.iter().position(|m| *m == material);
        let material = known.unwrap_or_else(|| {
            materials.push(material);
            materials.len() - 1
        });
        let first = group.first_triangle as u32 * 3;
        out::Part { indices: first..first + group.triangles as u32 * 3, material }
    }

    fn picture(&mut self, name: &str) -> Option<(usize, Clear)> {
        let path = self.all_over.map(str::to_owned).or_else(|| self.data.texture(self.name, name))?;
        let owner = Owner::of(self.name, name);
        let (data, pictures) = (self.data, &mut self.model.pictures);
        *self.pictures.entry(path).or_insert_with_key(|path| {
            let (picture, clear) = match owner {
                Some(owner) => {
                    let how = if owner == Owner::Clear { " owned" } else { " full" };
                    let painted = data.painted(path, how, |picture| {
                        owner.paint(&mut picture.rgba);
                        picture.packed = None;
                    });
                    (painted.ok()?, Clear::Owned)
                }
                None => {
                    let picture = data.picture(path).ok()?;
                    let holes = picture.rgba.chunks_exact(4).any(|p| p[3] < HOLE);
                    (picture, if holes { Clear::Somewhere } else { Clear::Nowhere })
                }
            };
            pictures.push(picture);
            Some((pictures.len() - 1, clear))
        })
    }
}

/// The files' colours say something else: they are black and clear on many trees and flags
/// that the game shows bright.
fn vertex(v: &Vertex) -> out::Vertex {
    let [uv, uv2, _] = v.uv;
    out::Vertex { place: v.place, normal: v.normal, uv, uv2, ..out::Vertex::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_owners_colour_is_apart() {
        assert_eq!(Owner::of("map/objects/Flag.GR2", "flag.dds"), Some(Owner::Clear));
        assert_eq!(Owner::of("ships/PV_R_Ship01.GR2", "PV_R_Ship01PC.dds"), Some(Owner::Full));
        assert_eq!(Owner::of("ships/PV_R_Ship01.GR2", "PV_R_Ship01.dds"), None);
        let mut flag = [200, 100, 50, 255, 200, 100, 50, 0];
        Owner::Clear.paint(&mut flag);
        assert_eq!(flag, [200, 100, 50, 0, 0, 0, 0, 255]);
        let mut sail = [200, 100, 50, 0, 255, 255, 255, 255];
        Owner::Full.paint(&mut sail);
        assert_eq!(sail, [200, 100, 50, 0, 0, 0, 0, 255]);
    }
}
