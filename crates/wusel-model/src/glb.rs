// SPDX-License-Identifier: GPL-3.0-or-later

//! `.glb`: glTF 2.0 in one file, as Blender and most other programs write it. Read is what models need, those
//! that move, too, with PNG or WebP pictures; whatever else a file says it cannot do without is an error, never a
//! wrong picture.

mod moves;

use serde_json::Value;

use crate::{Alpha, Clip, Error, Map, Material, Mesh, Model, Part, Picture, Result, Vertex};
use moves::{Bones, Skin};

const DAMAGED: Error = Error::Damaged("something is missing");
const DEEPEST: usize = 64;
/// What a file may need: numbers of fewer bits, and pictures as WebP. Both make it a lot smaller.
const KNOWN: [&str; 2] = ["KHR_mesh_quantization", WEBP];
const WEBP: &str = "EXT_texture_webp";
/// More than any model has: a small file may name the same numbers and pictures again and again.
const MOST_CORNERS: usize = 1 << 24;
const MOST_PIXELS: usize = 1 << 28;

/// What a file may still ask for.
struct Left {
    /// Each has one place at most: a few that name each other several times would never end
    nodes: usize,
    corners: usize,
}

impl Left {
    fn take(&mut self, corners: usize) -> Result<()> {
        self.corners = self.corners.checked_sub(corners).ok_or(Error::Damaged("too many triangles"))?;
        Ok(())
    }
}

struct Glb<'a> {
    json: Value,
    data: &'a [u8],
}

/// The model as it stands while nothing happens.
pub fn read(file: &[u8]) -> Result<Model> {
    Ok(Glb::open(file)?.model()?.0)
}

/// The same with all that it can do.
pub fn moving(file: &[u8]) -> Result<(Model, Vec<Clip>)> {
    let glb = Glb::open(file)?;
    let (model, bones) = glb.model()?;
    let clips = glb.clips(&model, &bones)?;
    Ok((model, clips))
}

/// Columns, as glTF has them.
type Matrix = [[f32; 4]; 4];
const ONE: Matrix =
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

fn after(a: Matrix, b: Matrix) -> Matrix {
    b.map(|c| std::array::from_fn(|i| (0..4).map(|k| a[k][i] * c[k]).sum()))
}

/// Where a corner comes with this matrix, and which way it looks.
#[derive(Clone)]
struct Turn {
    place: Matrix,
    normals: [[f32; 3]; 3],
    mirrored: bool,
}

impl Turn {
    fn new(m: Matrix) -> Turn {
        // Normals under a matrix with different sizes along the axes: its cofactors
        let part = |a: usize, b: usize| -> [f32; 3] {
            let next = |i: usize, by: usize| (i + by) % 3;
            std::array::from_fn(|i| m[a][next(i, 1)] * m[b][next(i, 2)] - m[a][next(i, 2)] * m[b][next(i, 1)])
        };
        let normals = [part(1, 2), part(2, 0), part(0, 1)];
        let mirrored = (0..3).map(|i| m[0][i] * normals[0][i]).sum::<f32>() < 0.0;
        Turn { place: m, normals, mirrored }
    }

    fn place(&self, p: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|i| (0..3).map(|k| self.place[k][i] * p[k]).sum::<f32>() + self.place[3][i])
    }

    fn normal(&self, n: [f32; 3]) -> [f32; 3] {
        let n: [f32; 3] = std::array::from_fn(|i| (0..3).map(|k| self.normals[k][i] * n[k]).sum());
        let length = n.iter().map(|n| n * n).sum::<f32>().sqrt();
        let sign = if self.mirrored { -1.0 } else { 1.0 };
        n.map(|n| sign * n / length.max(f32::MIN_POSITIVE))
    }
}

fn numbers<const N: usize>(value: &Value, missing: [f32; N]) -> [f32; N] {
    let given = value.as_array().filter(|a| a.len() == N);
    given.map_or(missing, |a| std::array::from_fn(|i| a[i].as_f64().unwrap_or(0.0) as f32))
}

fn number(value: &Value, missing: f32) -> f32 {
    value.as_f64().map_or(missing, |n| n as f32)
}

fn index(value: &Value) -> Option<usize> {
    value.as_u64().and_then(|n| usize::try_from(n).ok())
}

fn matrix(node: &Value) -> Matrix {
    if node["matrix"].is_array() {
        let m = numbers::<16>(&node["matrix"], [0.0; 16]);
        return std::array::from_fn(|c| std::array::from_fn(|r| m[c * 4 + r]));
    }
    let (at, turn, size) = parts(node);
    put(at, turn, size)
}

/// Where a node is, how it is turned and how large.
fn parts(node: &Value) -> ([f32; 3], [f32; 4], [f32; 3]) {
    let turn = numbers(&node["rotation"], [0.0, 0.0, 0.0, 1.0]);
    (numbers(&node["translation"], [0.0; 3]), turn, numbers(&node["scale"], [1.0; 3]))
}

fn put([i, j, k]: [f32; 3], [x, y, z, w]: [f32; 4], [a, b, c]: [f32; 3]) -> Matrix {
    let turn = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)],
        [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)],
        [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)],
    ];
    let column = |[x, y, z]: [f32; 3], s: f32| [x * s, y * s, z * s, 0.0];
    [column(turn[0], a), column(turn[1], b), column(turn[2], c), [i, j, k, 1.0]]
}

impl<'a> Glb<'a> {
    fn open(file: &'a [u8]) -> Result<Glb<'a>> {
        let word = |at: usize| {
            let bytes = file.get(at..at + 4)?;
            Some(u32::from_le_bytes(bytes.try_into().ok()?))
        };
        if !file.starts_with(b"glTF") || word(4) != Some(2) {
            return Err(Error::NoGlb);
        }
        let (mut at, mut json, mut data) = (12, None, &[][..]);
        while let (Some(size), Some(kind)) = (word(at), word(at + 4)) {
            let end = (at + 8).checked_add(size as usize);
            let part = end.and_then(|end| file.get(at + 8..end)).ok_or(DAMAGED)?;
            match &kind.to_le_bytes() {
                b"JSON" => json = serde_json::from_slice(part).ok(),
                b"BIN\0" => data = part,
                _ => {}
            }
            at += 8 + part.len();
        }
        let json: Value = json.ok_or(DAMAGED)?;
        let mut needed = json["extensionsRequired"].as_array().into_iter().flatten();
        if let Some(needed) = needed.find(|e| !e.as_str().is_some_and(|e| KNOWN.contains(&e))) {
            return Err(Error::Unknown(needed.as_str().unwrap_or("an extension").to_owned()));
        }
        Ok(Glb { json, data })
    }

    /// And which nodes its bones are.
    fn model(&self) -> Result<(Model, Bones)> {
        let mut model = Model::default();
        let mut pixels = 0;
        for image in self.list("images") {
            let picture = self.picture(image)?;
            pixels += picture.width as usize * picture.height as usize;
            if pixels > MOST_PIXELS {
                return Err(Error::Damaged("too many pictures"));
            }
            model.pictures.push(picture.into());
        }
        for material in self.list("materials") {
            model.materials.push(self.material(material)?);
        }
        let scene = self.json["scene"].as_u64().unwrap_or(0) as usize;
        let nodes = self.list("scenes").get(scene).and_then(|s| s["nodes"].as_array());
        let mut left = Left { nodes: self.list("nodes").len(), corners: MOST_CORNERS };
        let mut bones = self.bones()?;
        for node in nodes.into_iter().flatten() {
            self.node(node, (ONE, None), 0, &mut left, &mut bones, &mut model)?;
        }
        // (their bones may come after them)
        for (mesh, of, skin) in std::mem::take(&mut bones.skinned) {
            let skin = self.skin(&skin, &bones)?;
            model.meshes[mesh] = self.mesh(&of, &skin, &mut left)?;
        }
        // Parts without a material get the usual one
        let missing = model.materials.len();
        let parts = model.meshes.iter_mut().flat_map(|m| &mut m.parts);
        let bare: Vec<&mut Part> = parts.filter(|p| p.material >= missing).collect();
        if !bare.is_empty() {
            bare.into_iter().for_each(|p| p.material = missing);
            model.materials.push(Material::default());
        }
        Ok((model, bones))
    }

    fn list(&self, name: &str) -> &[Value] {
        self.json[name].as_array().map_or(&[], Vec::as_slice)
    }

    /// The bytes of a part of the file, and how far its objects are apart if it says so.
    fn bytes(&self, view: &Value) -> Option<(&'a [u8], Option<usize>)> {
        let view = self.list("bufferViews").get(index(view)?)?;
        let start = index(&view["byteOffset"]).unwrap_or(0);
        let end = start.checked_add(index(&view["byteLength"])?)?;
        // Only the buffer in the file itself
        let own = index(&view["buffer"]) == Some(0);
        Some((self.data.get(start..end).filter(|_| own)?, index(&view["byteStride"])))
    }

    /// The numbers of an accessor, `N` of them for each object; `missing` where it has fewer.
    fn rows<const N: usize>(&self, accessor: &Value, missing: f32) -> Result<Vec<[f32; N]>> {
        let accessor = index(accessor).and_then(|i| self.list("accessors").get(i));
        let accessor = accessor.ok_or(DAMAGED)?;
        if accessor["sparse"].is_object() {
            return Err(Error::Unknown("sparse accessors".into()));
        }
        let (data, stride) = self.bytes(&accessor["bufferView"]).ok_or(DAMAGED)?;
        let wide = match accessor["type"].as_str() {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            Some("MAT4") => 16,
            _ => return Err(DAMAGED),
        };
        let kind = accessor["componentType"].as_u64().unwrap_or(0);
        let (size, largest) = match kind {
            5120 => (1, 127.0),
            5121 => (1, 255.0),
            5122 => (2, 32767.0),
            5123 => (2, 65535.0),
            5125 | 5126 => (4, 1.0),
            _ => return Err(DAMAGED),
        };
        let part = if accessor["normalized"].as_bool() == Some(true) { largest } else { 1.0 };
        let read = |b: &[u8]| match kind {
            5120 => (f32::from(b[0] as i8) / part).max(-1.0),
            5121 => f32::from(b[0]) / part,
            5122 => (f32::from(i16::from_le_bytes([b[0], b[1]])) / part).max(-1.0),
            5123 => f32::from(u16::from_le_bytes([b[0], b[1]])) / part,
            5125 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32,
            _ => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        };
        let start = index(&accessor["byteOffset"]).unwrap_or(0);
        let data = data.get(start..).ok_or(DAMAGED)?;
        let stride = stride.unwrap_or(0).max(size * wide);
        let count = index(&accessor["count"]).unwrap_or(0);
        // (the last row ends with its numbers, not with the gap after them)
        let last = count.checked_sub(1).map(|last| last.checked_mul(stride));
        let end = last.map(|start| start.and_then(|s| s.checked_add(size * wide)));
        if end.is_some_and(|end| end.is_none_or(|end| end > data.len())) {
            return Err(DAMAGED);
        }
        let row = |i: usize| {
            let row = &data[i * stride..];
            std::array::from_fn(|n| if n < wide { read(&row[n * size..]) } else { missing })
        };
        Ok((0..count).map(row).collect())
    }

    /// `above`: where the node is that it hangs on, and which bone moves it.
    fn node(&self, node: &Value, above: (Matrix, Option<usize>), deep: usize, left: &mut Left, bones: &mut Bones, model: &mut Model) -> Result<()> {
        let number = index(node).ok_or(DAMAGED)?;
        let node = self.list("nodes").get(number).ok_or(DAMAGED)?;
        if deep > DEEPEST || left.nodes == 0 {
            return Err(Error::Damaged("nodes within themselves"));
        }
        left.nodes -= 1;
        let own = matrix(node);
        let whole = after(above.0, own);
        let on = match bones.is(number) {
            true => Some(bones.add(number, node, (own, whole), above.1, model)?),
            false => above.1,
        };
        if let Some(mesh) = index(&node["mesh"]) {
            let mesh = self.list("meshes").get(mesh).ok_or(DAMAGED)?;
            if node["skin"].is_null() {
                model.meshes.push(self.mesh(mesh, &Skin::one(whole, on), left)?);
            } else {
                // (where the node is does not matter then)
                bones.skinned.push((model.meshes.len(), mesh.clone(), node["skin"].clone()));
                model.meshes.push(Mesh::default());
            }
        }
        for child in node["children"].as_array().into_iter().flatten() {
            self.node(child, (whole, on), deep + 1, left, bones, model)?;
        }
        Ok(())
    }

    fn mesh(&self, mesh: &Value, skin: &Skin, left: &mut Left) -> Result<Mesh> {
        let mut out = Mesh { name: mesh["name"].as_str().unwrap_or("").into(), ..Mesh::default() };
        for primitive in mesh["primitives"].as_array().into_iter().flatten() {
            if primitive["mode"].as_u64().is_some_and(|mode| mode != 4) {
                return Err(Error::Unknown("something other than triangles".into()));
            }
            let has = &primitive["attributes"];
            if has["NORMAL"].is_null() {
                return Err(Error::Unknown("normals to be made".into()));
            }
            let places = self.rows::<3>(&has["POSITION"], 0.0)?;
            left.take(places.len())?;
            let normals = self.rows::<3>(&has["NORMAL"], 0.0)?;
            if normals.len() != places.len() {
                return Err(DAMAGED);
            }
            let first = out.vertices.len();
            let (holds, turns) = self.corners(has, skin, places.len())?;
            out.skin.extend(holds);
            out.vertices.extend(places.iter().zip(normals).zip(turns.iter().cycle()).map(|((p, n), turn)| {
                Vertex { place: turn.place(*p), normal: turn.normal(n), ..Vertex::default() }
            }));
            let new = &mut out.vertices[first..];
            if !has["TEXCOORD_0"].is_null() {
                let uvs = self.rows(&has["TEXCOORD_0"], 0.0)?;
                new.iter_mut().zip(uvs).for_each(|(v, uv)| v.uv = uv);
            }
            if !has["TEXCOORD_1"].is_null() {
                let uvs = self.rows(&has["TEXCOORD_1"], 0.0)?;
                new.iter_mut().zip(uvs).for_each(|(v, uv)| v.uv2 = uv);
            }
            if !has["COLOR_0"].is_null() {
                let colours = self.rows::<4>(&has["COLOR_0"], 1.0)?;
                let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
                new.iter_mut().zip(colours).for_each(|(v, c)| v.colour = c.map(byte));
            }
            let start = out.indices.len();
            if primitive["indices"].is_null() {
                out.indices.extend(first as u32..out.vertices.len() as u32);
            } else {
                let indices = self.indices(&primitive["indices"])?;
                left.take(indices.len())?;
                for index in indices {
                    if index as usize >= places.len() {
                        return Err(Error::Damaged("triangle without a vertex"));
                    }
                    out.indices.push(first as u32 + index);
                }
            }
            let new = &mut out.indices[start..];
            if skin.is_mirrored() {
                new.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
            }
            let end = start + (out.indices.len() - start) / 3 * 3;
            let material = index(&primitive["material"]).unwrap_or(usize::MAX);
            out.parts.push(Part { indices: start as u32..end as u32, material });
        }
        Ok(out)
    }

    /// Whole numbers, which a float would not hold beyond 24 bits.
    fn indices(&self, accessor: &Value) -> Result<Vec<u32>> {
        let found = index(accessor).and_then(|i| self.list("accessors").get(i)).ok_or(DAMAGED)?;
        if found["componentType"].as_u64() != Some(5125) {
            let rows = self.rows::<1>(accessor, 0.0)?;
            return Ok(rows.iter().map(|[n]| *n as u32).collect());
        }
        let (data, _) = self.bytes(&found["bufferView"]).ok_or(DAMAGED)?;
        let start = index(&found["byteOffset"]).unwrap_or(0);
        let size = index(&found["count"]).and_then(|c| c.checked_mul(4)).ok_or(DAMAGED)?;
        let end = start.checked_add(size).ok_or(DAMAGED)?;
        let data = data.get(start..end).ok_or(DAMAGED)?;
        Ok(data.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
    }

    fn map(&self, of: &Value) -> Result<Option<Map>> {
        if of.is_null() {
            return Ok(None);
        }
        let texture = index(&of["index"]).and_then(|i| self.list("textures").get(i));
        let source = |t: &Value| index(&t["extensions"][WEBP]["source"]).or(index(&t["source"]));
        let picture = texture.and_then(source).ok_or(DAMAGED)?;
        if picture >= self.list("images").len() {
            return Err(DAMAGED);
        }
        Ok(Some(Map { picture, second: of["texCoord"].as_u64() == Some(1) }))
    }

    fn material(&self, of: &Value) -> Result<Material> {
        let surface = &of["pbrMetallicRoughness"];
        let through = &of["extensions"]["KHR_materials_diffuse_transmission"];
        Ok(Material {
            name: of["name"].as_str().unwrap_or("").into(),
            colour: numbers(&surface["baseColorFactor"], [1.0; 4]),
            colour_map: self.map(&surface["baseColorTexture"])?,
            normal_map: self.map(&of["normalTexture"])?,
            rough: number(&surface["roughnessFactor"], 1.0),
            metal: number(&surface["metallicFactor"], 1.0),
            surface_map: self.map(&surface["metallicRoughnessTexture"])?,
            shade_map: self.map(&of["occlusionTexture"])?,
            glow: numbers(&of["emissiveFactor"], [0.0; 3]),
            glow_map: self.map(&of["emissiveTexture"])?,
            alpha: match of["alphaMode"].as_str() {
                Some("MASK") => Alpha::Cut(number(&of["alphaCutoff"], 0.5)),
                Some("BLEND") => Alpha::Blend,
                _ => Alpha::Solid,
            },
            through: number(&through["diffuseTransmissionFactor"], 0.0),
            // (our own: glTF has no word for wind)
            sway: number(&of["extras"]["sway"], 0.0),
            // (nor for clothes to choose)
            dyed: of["extras"]["dyed"] == true,
            owned: of["extras"]["owned"] == true,
        })
    }

    fn picture(&self, image: &Value) -> Result<Picture> {
        let Some((data, _)) = self.bytes(&image["bufferView"]) else {
            return Err(Error::Unknown("a picture that is not in the file".into()));
        };
        if !data.starts_with(b"\x89PNG") && !data.starts_with(b"RIFF") {
            return Err(Error::Unknown("pictures other than PNG and WebP".into()));
        }
        Picture::read(data)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A file with these contents.
    pub fn glb(json: &str, data: &[u8]) -> Vec<u8> {
        let mut json = json.as_bytes().to_vec();
        json.resize(json.len().next_multiple_of(4), b' ');
        let mut file = b"glTF".to_vec();
        for number in [2, (28 + json.len() + data.len()) as u32, json.len() as u32] {
            file.extend(number.to_le_bytes());
        }
        file.extend(b"JSON");
        file.extend(json);
        file.extend((data.len() as u32).to_le_bytes());
        file.extend(b"BIN\0");
        file.extend(data);
        file
    }

    const TRIANGLE: &str = r#"{"scenes":[{"nodes":[0]}],
        "nodes":[{"children":[1],"translation":[0,5,0]},
            {"mesh":0,"scale":[-2,2,2],"rotation":[0,0.70710678,0,0.70710678]}],
        "meshes":[{"name":"m","primitives":[{"attributes":{"POSITION":0,"NORMAL":0},"indices":1}]}],
        "bufferViews":[{"buffer":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":6}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"},
            {"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}]}"#;

    fn data() -> Vec<u8> {
        let numbers: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut data: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
        data.extend([0, 0, 1, 0, 2, 0, 0, 0]);
        data
    }

    #[test]
    fn places_turned_and_mirrored() {
        let model = read(&glb(TRIANGLE, &data())).unwrap();
        let mesh = &model.meshes[0];
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
        // A quarter around y: x goes to −z; mirrored before, so to +z
        assert!(near(mesh.vertices[0].place, [0.0, 5.0, 2.0]), "{:?}", mesh.vertices[0]);
        assert!(near(mesh.vertices[1].place, [0.0, 7.0, 0.0]));
        assert!(near(mesh.vertices[2].place, [2.0, 5.0, 0.0]));
        assert!(near(mesh.vertices[0].normal, [0.0, 0.0, 1.0]));
        // Mirroring turns the front to the back: put right
        assert_eq!(mesh.indices, [0, 2, 1]);
        assert_eq!(mesh.parts, [Part { indices: 0..3, material: 0 }]);
        assert_eq!(model.materials, [Material::default()]);
    }

    #[test]
    fn leaves_let_light_through() {
        let leaf = r#"{"materials":[{"extras":{"sway":0.5},"extensions":
            {"KHR_materials_diffuse_transmission":{"diffuseTransmissionFactor":0.25}}}],"#;
        let json = TRIANGLE.replacen('{', leaf, 1).replace("\"indices\":1", "\"indices\":1,\"material\":0");
        let model = read(&glb(&json, &data())).unwrap();
        assert_eq!((model.materials[0].through, model.materials[0].sway), (0.25, 0.5));
    }

    /// Places in 16 bits and normals in 8, both with a gap behind them, and a picture as WebP: as files are
    /// that have to be small.
    #[test]
    fn small_files() {
        let mut picture = Vec::new();
        image_webp::WebPEncoder::new(&mut picture).encode(&[1, 2, 3, 255, 4, 5, 6, 128], 2, 1, image_webp::ColorType::Rgba8).unwrap();
        picture.resize(picture.len().next_multiple_of(4), 0);
        let places: [[u16; 4]; 3] = [[65535, 0, 0, 0], [0, 65535, 0, 0], [0, 0, 32768, 0]];
        let mut data: Vec<u8> = places.iter().flatten().flat_map(|n| n.to_le_bytes()).collect();
        data.extend([127u8, 0, 0, 0, 0, 129, 0, 0, 0, 0, 127, 0]);
        data.extend(&picture);
        let json = format!(
            r#"{{"extensionsRequired":["KHR_mesh_quantization","EXT_texture_webp"],"scenes":[{{"nodes":[0]}}],
            "nodes":[{{"mesh":0,"scale":[4,4,4],"translation":[1,0,0]}}],
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1}},"material":0}}]}}],
            "materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}}}}],
            "textures":[{{"extensions":{{"EXT_texture_webp":{{"source":0}}}}}}],"images":[{{"bufferView":2}}],
            "bufferViews":[{{"buffer":0,"byteLength":24,"byteStride":8}},{{"buffer":0,"byteOffset":24,"byteLength":12,"byteStride":4}},
                {{"buffer":0,"byteOffset":36,"byteLength":{}}}],
            "accessors":[{{"bufferView":0,"componentType":5123,"normalized":true,"count":3,"type":"VEC3"}},
                {{"bufferView":1,"componentType":5120,"normalized":true,"count":3,"type":"VEC3"}}]}}"#,
            picture.len()
        );
        let model = read(&glb(&json, &data)).unwrap();
        let corners = &model.meshes[0].vertices;
        assert_eq!(corners[0].place, [5.0, 0.0, 0.0]);
        assert_eq!(corners[1].place, [1.0, 4.0, 0.0]);
        assert!((corners[2].place[2] - 2.0).abs() < 1e-4, "{:?}", corners[2]);
        assert_eq!([0, 1, 2].map(|i| corners[i].normal), [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(model.pictures[0].rgba, [1, 2, 3, 255, 4, 5, 6, 128]);
        assert_eq!(model.materials[0].colour_map, Some(Map { picture: 0, second: false }));
    }

    #[test]
    fn broken_files() {
        assert!(matches!(read(b"nothing"), Err(Error::NoGlb)));
        assert!(read(&glb(TRIANGLE, &data()[..30])).is_err());
        assert!(read(&glb(&TRIANGLE.replace("\"count\":3", "\"count\":4"), &data())).is_err());
        let loops = TRIANGLE.replace("\"mesh\":0", "\"children\":[0]");
        assert!(read(&glb(&loops, &data())).is_err());
        let needs = TRIANGLE.replacen('{', r#"{"extensionsRequired":["KHR_new"],"#, 1);
        let error = read(&glb(&needs, &data())).unwrap_err();
        assert_eq!(error.to_string(), "the model needs KHR_new");
        // Rows so far apart that adding it up goes beyond what a number holds
        let far = format!("\"byteLength\":36,\"byteStride\":{}", u64::MAX);
        assert!(read(&glb(&TRIANGLE.replace("\"byteLength\":36", &far), &data())).is_err());
    }

    /// Forty nodes that each name the next one twice: a billion visits and more, if somebody makes them all.
    #[test]
    fn nodes_named_twice() {
        let nodes: Vec<_> = (1..40).map(|next| format!(r#"{{"children":[{next},{next}]}}"#)).collect();
        let json = format!(r#"{{"scenes":[{{"nodes":[0]}}],"nodes":[{},{{}}]}}"#, nodes.join(","));
        let error = read(&glb(&json, &[])).unwrap_err();
        assert_eq!(error.to_string(), "damaged model: nodes within themselves");
    }
}
