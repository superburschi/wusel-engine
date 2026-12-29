// SPDX-License-Identifier: GPL-3.0-or-later

//! What a model file holds, ready to draw: meshes with their textures, in the world's axes.
//!
//! The axes of everything here: x to the east, y up, z to the south (towards somebody who
//! looks north), right-handed. The front of a house looks south. One unit is one of the game's.

use wusel_model::Affine;

use crate::granny::{File, Object};
use crate::{Error, Result};

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub meshes: Vec<Mesh>,
    pub skeletons: Vec<Vec<Bone>>,
    /// A map of the world made of the file's directions; `turn[i]` is where axis `i` goes
    axes: Axes,
}

/// Where the file's own axes go, and its scale: `axes[i]` is what axis `i` becomes.
pub type Axes = [[f32; 3]; 3];

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub name: String,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub groups: Vec<Group>,
    /// Names of the bones [`Vertex::bones`] counts
    pub bones: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    pub place: [f32; 3],
    pub normal: [f32; 3],
    /// Texture, light map, colour variation
    pub uv: [[f32; 2]; 3],
    pub colour: [f32; 4],
    pub weights: [f32; 4],
    pub bones: [u8; 4],
}

/// Triangles with one material.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    /// Three indices each
    pub first_triangle: usize,
    pub triangles: usize,
    pub material: Material,
}

/// Textures by file name; they lie in the model's folder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Material {
    pub name: String,
    pub texture: Option<String>,
    /// Shows where little light comes
    pub light_map: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    /// Place, turn (x y z w) and 3×3 numbers in the parent, in the file's axes
    pub transform: Transform,
    /// From the model to the bone while it rests, in the file's axes
    pub unbind: Affine,
}

/// Place, turn (x y z w) and stretch.
pub type Transform = ([f32; 3], [f32; 4], [f32; 9]);

pub(crate) const NO_STRETCH: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

pub(crate) fn affine(place: [f32; 3], turn: [f32; 4], stretch: [f32; 9]) -> Affine {
    let stretch = Affine(std::array::from_fn(|r| [stretch[r * 3], stretch[r * 3 + 1], stretch[r * 3 + 2], 0.0]));
    Affine::place(place).of(&Affine::turn(turn)).of(&stretch)
}

/// What a matrix in the file's axes is in the world's.
pub(crate) fn turned_over(axes: &Axes, matrix: &Affine) -> Affine {
    let there = Affine(std::array::from_fn(|r| [axes[0][r], axes[1][r], axes[2][r], 0.0]));
    let back = there.inverse().unwrap_or_default();
    there.of(matrix).of(&back)
}

/// The lowest and the highest corner of a box.
pub type Bounds = [[f32; 3]; 2];

fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

impl Model {
    pub fn parse(file: &[u8]) -> Result<Model> {
        let file = File::parse(file)?;
        let root = file.root();
        root.fields()?;
        let axes = axes(root.object("ArtToolInfo"));
        let meshes = root.objects("Meshes").iter().map(|m| mesh(m, axes)).collect::<Result<_>>()?;
        let skeletons = root.objects("Skeletons");
        let bones = |s: &Object| s.objects("Bones").iter().map(bone).collect();
        Ok(Model { meshes, skeletons: skeletons.iter().map(bones).collect(), axes })
    }

    /// Where the file's own axes went, and its scale.
    pub fn axes(&self) -> Axes {
        self.axes
    }

    /// The bones of the first skeleton in the world's axes.
    pub fn bones(&self) -> Vec<wusel_model::Bone> {
        let bones = self.skeletons.first().map_or(&[][..], |s| s);
        let bone = |(i, b): (usize, &Bone)| {
            let (place, turn, stretch) = b.transform;
            wusel_model::Bone {
                name: b.name.clone(),
                parent: b.parent.filter(|p| *p < i),
                rest: turned_over(&self.axes, &affine(place, turn, stretch)),
                unbind: turned_over(&self.axes, &b.unbind),
            }
        };
        bones.iter().enumerate().map(bone).collect()
    }

    /// The box around all vertices.
    pub fn bounds(&self) -> Option<Bounds> {
        let mut places = self.meshes.iter().flat_map(|m| &m.vertices).map(|v| v.place);
        let first = places.next()?;
        Some(places.fold([first; 2], |[low, high], p| {
            [
                std::array::from_fn(|i| low[i].min(p[i])),
                std::array::from_fn(|i| high[i].max(p[i])),
            ]
        }))
    }
}

/// The file's right becomes north, its up up and its back east.
pub(crate) fn axes(info: Option<Object>) -> Axes {
    let vector = |name: &str, other: [f32; 3]| {
        let numbers = info.and_then(|i| i.numbers(name));
        numbers.and_then(|v| <[f32; 3]>::try_from(v).ok()).unwrap_or(other)
    };
    let right = vector("RightVector", [1.0, 0.0, 0.0]);
    let up = vector("UpVector", [0.0, 1.0, 0.0]);
    let back = vector("BackVector", [0.0, 0.0, 1.0]);
    let units = info.and_then(|i| i.number("UnitsPerMeter")).filter(|&u| u > 0.0).unwrap_or(1.0);
    std::array::from_fn(|i| [back[i] / units, up[i] / units, -right[i] / units])
}

fn turned(axes: Axes, v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| (0..3).map(|a| axes[a][i] * v[a]).sum())
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = v.iter().map(|a| a * a).sum::<f32>().sqrt();
    if length > 0.0 { v.map(|a| a / length) } else { [0.0, 1.0, 0.0] }
}

fn bone(bone: &Object) -> Bone {
    // Four rows of four, for a row of numbers in front of it
    let unbind = bone.numbers("InverseWorldTransform").filter(|m| m.len() == 16);
    let unbind = unbind.map(|m| Affine(std::array::from_fn(|r| std::array::from_fn(|c| m[c * 4 + r]))));
    Bone {
        name: bone.text("Name").unwrap_or_default(),
        parent: bone.integer("ParentIndex").and_then(|p| usize::try_from(p).ok()),
        transform: bone.transform("Transform").unwrap_or(([0.0; 3], [0.0, 0.0, 0.0, 1.0], NO_STRETCH)),
        unbind: unbind.unwrap_or_default(),
    }
}

fn mesh(mesh: &Object, axes: Axes) -> Result<Mesh> {
    let name = mesh.text("Name").unwrap_or_default();
    let vertices = mesh.object("PrimaryVertexData").and_then(|d| d.row("Vertices"));
    let topology = mesh.object("PrimaryTopology");
    let (Some(row), Some(topology)) = (vertices, topology) else {
        return Ok(Mesh { name, ..Mesh::default() });
    };
    let mut vertices = vec![Vertex::default(); row.count];
    let mut fill = |put: &mut dyn FnMut(&mut Vertex, [f32; 4]), name: &str, missing: [f32; 4]| {
        let numbers = row.numbers::<4>(name);
        let numbers = numbers.unwrap_or_else(|| vec![missing; row.count]);
        vertices.iter_mut().zip(numbers).for_each(|(v, n)| put(v, n));
    };
    fill(&mut |v, [x, y, z, _]| v.place = turned(axes, [x, y, z]), "Position", [0.0; 4]);
    let up = [0.0; 4];
    fill(&mut |v, [x, y, z, _]| v.normal = unit(turned(axes, [x, y, z])), "Normal", up);
    for i in 0..3 {
        let name = format!("TextureCoordinates{i}");
        fill(&mut |v, [x, y, ..]| v.uv[i] = [x, y], &name, [0.0; 4]);
    }
    fill(&mut |v, n| v.colour = n, "DiffuseColor0", [1.0; 4]);
    fill(&mut |v, n| v.weights = n, "BoneWeights", [1.0, 0.0, 0.0, 0.0]);
    fill(&mut |v, n| v.bones = n.map(|n| n as u8), "BoneIndices", [0.0; 4]);

    let indices = ["Indices16", "Indices"].iter().filter_map(|name| topology.row(name));
    let indices = indices.map(|row| row.integers()).find(|i| !i.is_empty()).unwrap_or_default();
    if indices.iter().any(|&i| i as usize >= vertices.len()) {
        return Err(Error::Damaged("triangle without a vertex"));
    }
    let materials: Vec<Material> = (mesh.objects("MaterialBindings").iter())
        .map(|b| b.object("Material").map(material).unwrap_or_default())
        .collect();
    let mut groups = Vec::new();
    for group in topology.objects("Groups") {
        let number = |name| group.integer(name).and_then(|n| usize::try_from(n).ok());
        let (Some(first_triangle), Some(triangles)) = (number("TriFirst"), number("TriCount"))
        else {
            return Err(Error::Damaged("wrong group of triangles"));
        };
        if first_triangle.saturating_add(triangles) > indices.len() / 3 {
            return Err(Error::Damaged("wrong group of triangles"));
        }
        let material = number("MaterialIndex").and_then(|i| materials.get(i));
        let material = material.cloned().unwrap_or_default();
        groups.push(Group { first_triangle, triangles, material });
    }
    let bones = mesh.objects("BoneBindings");
    let bones = bones.iter().map(|b| b.text("BoneName").unwrap_or_default()).collect();
    Ok(Mesh { name, vertices, indices, groups, bones })
}

fn material(material: Object) -> Material {
    let file = |m: Object| {
        let name = m.object("Texture")?.text("FromFileName")?;
        Some(base_name(&name).to_owned()).filter(|name| !name.is_empty())
    };
    let mut found = Material {
        name: material.text("Name").unwrap_or_default(),
        texture: file(material),
        light_map: None,
    };
    for map in material.objects("Maps") {
        let Some(name) = map.object("Map").and_then(file) else { continue };
        match map.text("Usage").as_deref() {
            Some("Self-Illumination") => found.light_map = Some(name),
            _ if found.texture.is_none() => found.texture = Some(name),
            _ => {}
        }
    }
    found
}
