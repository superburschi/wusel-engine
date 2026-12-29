// SPDX-License-Identifier: GPL-3.0-or-later

//! What stands where a house or a ship is being built. The files have a mesh for each piece of it, named
//! by a number: they are put up in that order.

use wusel_model::{Affine, Alpha, Bone, Clip, Hold, Model};

use crate::people::LEFT;
use crate::{Data, Error, Result};

/// The pieces of a house as one model with a bone for each of them, and a clip whose first pose has none of
/// them, the next one the first … A piece takes a second of it.
pub fn of_house(data: &Data, file: &str) -> Result<(Model, Clip)> {
    pieces(data.look(file)?)
}

/// Those of a ship, as large as the ship and turned as [`crate::people::Skeleton::of_ship`] does it.
pub fn of_ship(data: &Data, file: &str, scale: f32) -> Result<(Model, Clip)> {
    let mut model = data.look(file)?;
    model.scale(scale);
    model.moved(&LEFT);
    pieces(model)
}

fn pieces(mut model: Model) -> Result<(Model, Clip)> {
    let blend = |m: usize| model.materials[m].alpha == Alpha::Blend;
    model.meshes.retain(|m| !m.indices.is_empty() && !m.parts.iter().any(|p| blend(p.material)));
    // (what has no number has always been there)
    model.meshes.sort_by_key(|m| m.name.parse().unwrap_or(0));
    let many = model.meshes.len();
    if !(1..256).contains(&many) {
        return Err(Error::Damaged("nothing to put together"));
    }
    for (n, mesh) in model.meshes.iter_mut().enumerate() {
        mesh.skin = vec![Hold { bones: [n as u8, 0, 0, 0], parts: [255, 0, 0, 0] }; mesh.vertices.len()];
    }
    model.bones = model.meshes.iter().map(|m| Bone { name: m.name.clone(), ..Bone::default() }).collect();
    model.join();
    let nowhere = Affine([[0.0; 4]; 3]);
    let poses = (0..=many).flat_map(|there| (0..many).map(move |n| if n < there { Affine::ONE } else { nowhere }));
    let clip = Clip { name: "pieces".into(), seconds: many as f32, bones: many, poses: poses.collect() };
    Ok((model, clip))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wusel_model::{Material, Mesh, Part, Vertex};

    #[test]
    fn one_after_the_other() {
        let piece = |name: &str, x: f32, material| Mesh {
            name: name.into(),
            vertices: [0.0, 1.0, 2.0].map(|y| Vertex { place: [x, y, 0.0], ..Vertex::default() }).to_vec(),
            indices: vec![0, 1, 2],
            parts: vec![Part { indices: 0..3, material }],
            ..Mesh::default()
        };
        let glass = Material { alpha: Alpha::Blend, ..Material::default() };
        let model = Model {
            meshes: vec![piece("10", 3.0, 0), piece("2", 2.0, 0), piece("Ground", 9.0, 1), piece("01", 1.0, 0)],
            materials: vec![Material::default(), glass],
            ..Model::default()
        };
        let (model, clip) = pieces(model).unwrap();
        assert_eq!((model.meshes.len(), clip.steps(), clip.bones), (1, 3, 3));
        // Where each piece's first corner is, and whether it is as large as it should be
        let there = |step: usize| {
            let places = model.posed(0, clip.pose(step));
            places.chunks(3).filter(|p| p[2][1] == 2.0).map(|p| p[0][0]).collect::<Vec<_>>()
        };
        assert_eq!([0, 1, 2, 3].map(there), [vec![], vec![1.0], vec![1.0, 2.0], vec![1.0, 2.0, 3.0]]);
        assert!(pieces(Model::default()).is_err());
    }
}
