// SPDX-License-Identifier: GPL-3.0-or-later

//! A model as the 3D renderer wants it, wherever it comes from. Built like glTF 2.0, the
//! usual format of today: surfaces that tell how rough and how metallic they are, with maps
//! for bumps and for shade. New models are `.glb` files ([`glb::read`]), as Blender writes
//! them; the readers of old games' files fill in what their files know and leave the rest.
//!
//! Axes as in glTF: y up, right-handed. In the world x goes to the east and z to the south,
//! so the front of a model looks south.

mod coarse;
pub mod effect;
pub mod glb;
pub mod motion;
mod trim;

use std::io::Cursor;
use std::ops::Range;
use std::sync::Arc;

pub use coarse::coarser;
pub use effect::Effect;
pub use motion::{Affine, Bone, Clip, Hold};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("not a .glb file")]
    NoGlb,
    #[error("damaged model: {0}")]
    Damaged(&'static str),
    /// Allowed in glTF, but not read here
    #[error("the model needs {0}")]
    Unknown(String),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    /// Many models may have the same one: then the card gets it once
    pub pictures: Vec<Arc<Picture>>,
    /// What moves in it; a parent comes before its children
    pub bones: Vec<Bone>,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub name: String,
    pub vertices: Vec<Vertex>,
    /// What each vertex hangs on, or nothing for a mesh that never moves
    pub skin: Vec<Hold>,
    /// Three for a triangle, counter-clockwise as seen from its front
    pub indices: Vec<u32>,
    pub parts: Vec<Part>,
}

/// Triangles with one material.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub indices: Range<u32>,
    pub material: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub place: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// A second place on the pictures, mostly for shade
    pub uv2: [f32; 2],
    /// Times the material's colour; not a screen colour but light, as in glTF
    pub colour: [u8; 4],
}

impl Default for Vertex {
    fn default() -> Vertex {
        let up = [0.0, 1.0, 0.0];
        Vertex { place: [0.0; 3], normal: up, uv: [0.0; 2], uv2: [0.0; 2], colour: [255; 4] }
    }
}

/// A picture of the model on a surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Map {
    /// Number in [`Model::pictures`]
    pub picture: usize,
    /// Its places are [`Vertex::uv2`]
    pub second: bool,
}

/// How a surface looks. Every map is multiplied by the number or colour beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    pub colour: [f32; 4],
    pub colour_map: Option<Map>,
    /// Bumps: red and green are the slope to the right and up
    pub normal_map: Option<Map>,
    pub rough: f32,
    pub metal: f32,
    /// Green: how rough, blue: how metallic
    pub surface_map: Option<Map>,
    /// Red: how much of the light from the sky comes there. The sun does not care
    pub shade_map: Option<Map>,
    /// Light of its own
    pub glow: [f32; 3],
    pub glow_map: Option<Map>,
    pub alpha: Alpha,
    /// Part of the light that comes out behind it, as with leaves. Its vertices then have the
    /// directions of the whole crown, for both sides
    pub through: f32,
    /// How far the wind moves it, in the model's units; [`Vertex::uv2`] says how much of that a
    /// place gets, first as a whole, then each leaf by itself. 0: not at all
    pub sway: f32,
    /// The colour map has no colours: red says which of the 16 kinds of a [`Suit`] is there (from 1;
    /// 0 is nowhere on the model), green how bright, blue how much it shines, and what alpha leaves
    /// is in the colour of the owner. So people with one picture may all look different
    pub dyed: bool,
    /// Alpha of the colour map is no alpha but how much of the owner's colour is to be added: flags,
    /// sails. Only for solid ones
    pub owned: bool,
}

impl Default for Material {
    fn default() -> Material {
        Material {
            name: String::new(),
            colour: [1.0; 4],
            colour_map: None,
            normal_map: None,
            rough: 1.0,
            metal: 0.0,
            surface_map: None,
            shade_map: None,
            glow: [0.0; 3],
            glow_map: None,
            alpha: Alpha::Solid,
            through: 0.0,
            sway: 0.0,
            dyed: false,
            owned: false,
        }
    }
}

/// The colours for a surface that is [`Material::dyed`]: for each of 16 kinds of stuff (skin, hair,
/// trousers …) 16 shades from dark to bright, as a screen shows them.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Suit(pub [[[u8; 4]; 16]; 16]);

/// How alpha is taken.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Alpha {
    /// Not at all
    #[default]
    Solid,
    /// Less than this is a hole: leaves, fences
    Cut(f32),
    /// Half there: marks on the ground. Drawn last, hides nothing
    Blend,
}

/// Four bytes a pixel (red, green, blue, alpha), line by line from the top.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// The same as graphics cards have it, if it came like that
    pub packed: Option<Packed>,
}

/// Pixels along a side of a picture, as many as every graphics card takes.
const LARGEST: u32 = 8192;

/// A picture in blocks of 4×4 pixels, and after it all its smaller sizes down to a single pixel, each half
/// as large as the one before.
#[derive(Clone, Debug, PartialEq)]
pub struct Packed {
    pub blocks: Blocks,
    pub bytes: Vec<u8>,
}

/// How the pixels of a block are written; the names are those of the cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocks {
    Bc1,
    Bc2,
    Bc3,
}

impl Blocks {
    /// Bytes of each.
    pub fn size(self) -> usize {
        if self == Blocks::Bc1 { 8 } else { 16 }
    }
}

impl Packed {
    /// `bytes` begins with them; tells none if something is missing, or cards don't take pictures of that size.
    pub fn new(blocks: Blocks, (width, height): (u32, u32), mut bytes: Vec<u8>) -> Option<Packed> {
        let long = Packed::sizes(blocks, (width, height)).last()?.2.end;
        let fits = width.is_multiple_of(4) && height.is_multiple_of(4) && bytes.len() >= long;
        bytes.truncate(long);
        fits.then_some(Packed { blocks, bytes })
    }

    /// Of each size how large it is, and where its bytes are.
    pub fn sizes(blocks: Blocks, (width, height): (u32, u32)) -> impl Iterator<Item = (u32, u32, Range<usize>)> {
        let mut from = 0;
        (0..=width.max(height).max(1).ilog2()).map(move |level| {
            let [w, h] = [width, height].map(|n| (n >> level).max(1));
            let long = w.div_ceil(4) as usize * h.div_ceil(4) as usize * blocks.size();
            from += long;
            (w, h, from - long..from)
        })
    }
}

impl Picture {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Picture {
        Picture { width, height, rgba, packed: None }
    }

    /// A PNG or WebP file.
    pub fn read(file: &[u8]) -> Result<Picture> {
        if file.starts_with(b"RIFF") { Picture::webp(file) } else { Picture::png(file) }
    }

    /// How large it says it is is looked at before room is made for it.
    pub fn webp(file: &[u8]) -> Result<Picture> {
        let wrong = |_| Error::Damaged("wrong picture");
        let mut decoder = image_webp::WebPDecoder::new(Cursor::new(file)).map_err(wrong)?;
        let (width, height) = decoder.dimensions();
        if width.max(height) > LARGEST {
            return Err(Error::Damaged("picture too large"));
        }
        let mut bytes = vec![0; decoder.output_buffer_size().ok_or(Error::Damaged("picture too large"))?];
        decoder.read_image(&mut bytes).map_err(wrong)?;
        if !decoder.has_alpha() {
            bytes = bytes.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
        }
        Ok(Picture::new(width, height, bytes))
    }

    /// The same for a PNG file.
    pub fn png(file: &[u8]) -> Result<Picture> {
        let wrong = |_| Error::Damaged("wrong picture");
        let mut decoder = png::Decoder::new(Cursor::new(file));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let (width, height) = decoder.read_header_info().map_err(wrong)?.size();
        if width.max(height) > LARGEST {
            return Err(Error::Damaged("picture too large"));
        }
        let mut reader = decoder.read_info().map_err(wrong)?;
        let mut bytes = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut bytes).map_err(wrong)?;
        bytes.truncate(info.buffer_size());
        let rgba = match info.color_type {
            png::ColorType::Rgba => bytes,
            png::ColorType::Rgb => bytes.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
            png::ColorType::Grayscale => bytes.iter().flat_map(|&p| [p, p, p, 255]).collect(),
            png::ColorType::GrayscaleAlpha => {
                bytes.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect()
            }
            png::ColorType::Indexed => return Err(Error::Damaged("wrong picture")),
        };
        Ok(Picture::new(info.width, info.height, rgba))
    }

    /// Has no pixel that belongs to this triangle of it, or is next to it, less alpha than `least`?
    fn is_full(&self, corners: [[f32; 2]; 3], least: f32) -> bool {
        let size = [self.width as f32, self.height as f32];
        let [a, b, c] = corners.map(|uv| [0, 1].map(|i| uv[i] * size[i] - 0.5));
        let ends = [0, 1].map(|i| (a[i].min(b[i]).min(c[i]), a[i].max(b[i]).max(c[i])));
        // Shown more than once it shows all of it
        let all = (0..2).any(|i| ends[i].1 - ends[i].0 > size[i] + 0.01);
        let ends = [0, 1].map(|i| match all {
            true => (0, size[i] as i64 - 1),
            false => (ends[i].0.floor() as i64, ends[i].1.ceil() as i64),
        });
        let turned = if (b[0] - a[0]) * (c[1] - a[1]) > (b[1] - a[1]) * (c[0] - a[0]) { 1.0 } else { -1.0 };
        let sides = [(a, b), (b, c), (c, a)].map(|(from, to)| {
            let across = [to[1] - from[1], from[0] - to[0]];
            let long = across[0].hypot(across[1]).max(1e-6);
            (from, across.map(|x| x / long * turned))
        });
        let least = (least * 255.0).ceil() as u8;
        let (wide, high) = (i64::from(self.width), i64::from(self.height));
        (ends[1].0..=ends[1].1).all(|y| {
            // Those of this row that are not more than a pixel and its neighbour outside of a side
            let (mut from, mut to) = (ends[0].0 as f32, ends[0].1 as f32);
            for (corner, across) in sides.iter().filter(|_| !all) {
                let rest = 1.5 - (y as f32 - corner[1]) * across[1];
                if across[0].abs() > 1e-6 {
                    let end = corner[0] + rest / across[0];
                    if across[0] > 0.0 { to = to.min(end) } else { from = from.max(end) }
                } else if rest < 0.0 {
                    return true;
                }
            }
            let (mut from, to) = (from.ceil() as i64, to.floor() as i64 + 1);
            let row = &self.rgba[(y.rem_euclid(high) * wide) as usize * 4..][..wide as usize * 4];
            while from < to {
                let x = from.rem_euclid(wide);
                let many = (to - from).min(wide - x);
                let pixels = &row[x as usize * 4..(x + many) as usize * 4];
                // (many at once: that is what processors are fast at)
                if pixels.chunks(256).any(|some| some.chunks_exact(4).fold(false, |hole, p| hole | (p[3] < least))) {
                    return false;
                }
                from += many;
            }
            true
        })
    }
}

impl Mesh {
    /// Some of its triangles, with the corners they need.
    pub fn some(&self, wanted: impl Fn(&[u32]) -> bool) -> Mesh {
        let mut new = Mesh { name: self.name.clone(), ..Mesh::default() };
        let mut known = vec![u32::MAX; self.vertices.len()];
        for part in &self.parts {
            let from = new.indices.len() as u32;
            let of = &self.indices[part.indices.start as usize..part.indices.end as usize];
            for corner in of.chunks_exact(3).filter(|three| wanted(three)).flatten().map(|i| *i as usize) {
                if known[corner] == u32::MAX {
                    known[corner] = new.vertices.len() as u32;
                    new.vertices.push(self.vertices[corner]);
                    new.skin.extend(self.skin.get(corner));
                }
                new.indices.push(known[corner]);
            }
            let to = new.indices.len() as u32;
            if to > from {
                new.parts.push(Part { indices: from..to, material: part.material });
            }
        }
        new
    }

    /// Lets it hang on fewer bones, which are given by their old numbers; tells no if it needs others.
    pub fn renumber(&mut self, bones: &[usize]) -> bool {
        let mut all = true;
        for hold in &mut self.skin {
            for (bone, part) in hold.bones.iter_mut().zip(hold.parts) {
                let new = bones.iter().position(|b| *b == usize::from(*bone));
                all &= part == 0 || new.is_some();
                *bone = new.unwrap_or(0) as u8;
            }
        }
        all
    }
}

impl Model {
    /// Puts another one beside it, which hangs on the same bones if on any.
    pub fn with(&mut self, other: Model) {
        let (pictures, materials) = (self.pictures.len(), self.materials.len());
        self.pictures.extend(other.pictures);
        self.materials.extend(other.materials.into_iter().map(|mut material| {
            let maps = [&mut material.colour_map, &mut material.normal_map, &mut material.surface_map, &mut material.shade_map, &mut material.glow_map];
            maps.into_iter().flatten().for_each(|map| map.picture += pictures);
            material
        }));
        self.meshes.extend(other.meshes.into_iter().map(|mut mesh| {
            mesh.parts.iter_mut().for_each(|part| part.material += materials);
            mesh
        }));
    }

    /// Makes one mesh of all, with one part for each material.
    pub fn join(&mut self) {
        let mut all = Mesh::default();
        let mut parts = vec![Vec::new(); self.materials.len()];
        let moves = self.meshes.iter().any(|m| !m.skin.is_empty());
        for mut mesh in std::mem::take(&mut self.meshes) {
            let first = all.vertices.len() as u32;
            if moves {
                mesh.skin.resize(mesh.vertices.len(), Hold::default());
                all.skin.extend(mesh.skin);
            }
            all.vertices.extend(mesh.vertices);
            for part in mesh.parts {
                let indices = &mesh.indices[part.indices.start as usize..part.indices.end as usize];
                if let Some(of) = parts.get_mut(part.material) {
                    of.extend(indices.iter().map(|i| i + first));
                }
            }
        }
        for (material, indices) in parts.into_iter().enumerate().filter(|(_, i)| !i.is_empty()) {
            let from = all.indices.len() as u32;
            all.indices.extend(indices);
            all.parts.push(Part { indices: from..all.indices.len() as u32, material });
        }
        self.meshes = vec![all];
    }

    /// Triangles whose piece of the picture has no hole get a solid material: they are drawn much
    /// faster. (One picture often has all of a house, and somewhere on it a fence.)
    pub fn part_holes(&mut self) {
        let mut solid = vec![None; self.materials.len()];
        for (i, solid) in solid.iter_mut().enumerate() {
            let of = &self.materials[i];
            if matches!(of.alpha, Alpha::Cut(cut) if of.colour[3] >= cut) {
                *solid = Some(self.materials.len());
                self.materials.push(Material { alpha: Alpha::Solid, ..of.clone() });
            }
        }
        for mesh in &mut self.meshes {
            for part in std::mem::take(&mut mesh.parts) {
                let Some(solid) = solid.get(part.material).copied().flatten() else {
                    mesh.parts.push(part);
                    continue;
                };
                let of = &self.materials[part.material];
                let Alpha::Cut(cut) = of.alpha else { unreachable!("only those have one") };
                let map = of.colour_map.and_then(|map| Some((self.pictures.get(map.picture)?, map.second)));
                let indices = &mut mesh.indices[part.indices.start as usize..part.indices.end as usize];
                let full = |three: &[u32]| {
                    let corners = [0, 1, 2].map(|i| &mesh.vertices[three[i] as usize]);
                    corners.iter().all(|v| v.colour[3] == 255)
                        && map.is_none_or(|(picture, second)| {
                            picture.is_full(corners.map(|v| if second { v.uv2 } else { v.uv }), cut / of.colour[3])
                        })
                };
                let (full, holed): (Vec<_>, Vec<_>) = indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).partition(|t| full(t));
                let middle = part.indices.start + 3 * full.len() as u32;
                indices.iter_mut().zip(full.into_iter().chain(holed).flatten()).for_each(|(to, i)| *to = i);
                let parts = [(part.indices.start..middle, solid), (middle..part.indices.end, part.material)];
                mesh.parts.extend(parts.into_iter().filter(|p| !p.0.is_empty()).map(|(indices, material)| Part { indices, material }));
            }
        }
    }

    /// The lowest and the highest corner of a box around everything.
    pub fn bounds(&self) -> Option<[[f32; 3]; 2]> {
        let mut places = self.meshes.iter().flat_map(|m| &m.vertices).map(|v| v.place);
        let first = places.next()?;
        Some(places.fold([first; 2], |[low, high], p| {
            let low = std::array::from_fn(|i| low[i].min(p[i]));
            [low, std::array::from_fn(|i| high[i].max(p[i]))]
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two squares side by side on a picture whose right half has a hole.
    fn squares() -> Model {
        let corner = |x: f32, y: f32| Vertex { place: [x, y, 0.0], uv: [x / 2.0, y], ..Vertex::default() };
        let vertices = [0.0, 1.0, 2.0].iter().flat_map(|x| [corner(*x, 0.0), corner(*x, 1.0)]).collect();
        let indices = vec![0, 1, 2, 2, 1, 3, 2, 3, 4, 4, 3, 5];
        let mut rgba = [90, 90, 90, 255].repeat(32 * 16);
        // (in the lower right corner)
        rgba[(14 * 32 + 30) * 4 + 3] = 0;
        Model {
            meshes: vec![Mesh { vertices, indices, parts: vec![Part { indices: 0..12, material: 0 }], ..Mesh::default() }],
            materials: vec![Material {
                alpha: Alpha::Cut(0.5),
                colour_map: Some(Map { picture: 0, second: false }),
                ..Material::default()
            }],
            pictures: vec![Picture::new(32, 16, rgba).into()],
            bones: Vec::new(),
        }
    }

    #[test]
    fn a_model_beside_another_one_keeps_its_own_pictures() {
        let mut both = squares();
        let mut other = squares();
        other.materials[0].alpha = Alpha::Blend;
        both.with(other);
        both.join();
        assert_eq!((both.meshes.len(), both.pictures.len()), (1, 2));
        let shown = both.meshes[0].parts.iter().map(|p| (p.indices.clone(), &both.materials[p.material]));
        let shown = shown.map(|(indices, m)| (indices, m.alpha, m.colour_map.as_ref().map(|map| map.picture))).collect::<Vec<_>>();
        assert_eq!(shown, [(0..12, Alpha::Cut(0.5), Some(0)), (12..24, Alpha::Blend, Some(1))]);
    }

    /// A few bytes that say they are a picture of 1.6 billion pixels: refused before there is room for it.
    #[test]
    fn pictures_too_large_to_be_true() {
        let mut file = Vec::new();
        let mut encoder = png::Encoder::new(&mut file, 40_000, 40_000);
        encoder.set_color(png::ColorType::Rgba);
        drop(encoder.write_header().unwrap());
        assert_eq!(Picture::png(&file).unwrap_err().to_string(), "damaged model: picture too large");
        let mut file = Vec::new();
        let mut encoder = png::Encoder::new(&mut file, 2, 1);
        encoder.set_color(png::ColorType::GrayscaleAlpha);
        encoder.write_header().unwrap().write_image_data(&[9, 8, 7, 6]).unwrap();
        assert_eq!(Picture::png(&file).unwrap(), Picture::new(2, 1, vec![9, 9, 9, 8, 7, 7, 7, 6]));
    }

    #[test]
    fn blocks_down_to_one_pixel() {
        let sizes: Vec<_> = Packed::sizes(Blocks::Bc1, (16, 8)).collect();
        assert_eq!(sizes, [(16, 8, 0..64), (8, 4, 64..80), (4, 2, 80..88), (2, 1, 88..96), (1, 1, 96..104)]);
        assert_eq!(Packed::new(Blocks::Bc1, (16, 8), vec![7; 200]).unwrap().bytes.len(), 104);
        assert!(Packed::new(Blocks::Bc2, (16, 8), vec![7; 200]).is_none());
        assert!(Packed::new(Blocks::Bc1, (6, 8), vec![7; 200]).is_none());
    }

    #[test]
    fn a_part_of_a_mesh_takes_its_corners_along() {
        let mut whole = squares().meshes.remove(0);
        whole.skin = (0..6).map(|i| Hold { bones: [i / 2, 0, 0, 0], parts: [255, 0, 0, 0] }).collect();
        let mut right = whole.some(|three| three.iter().any(|i| *i > 3));
        assert_eq!((right.vertices.len(), &right.indices[..], &right.parts[..]), (4, &[0, 1, 2, 2, 1, 3][..], &[Part { indices: 0..6, material: 0 }][..]));
        assert_eq!(right.vertices[3].place, [2.0, 1.0, 0.0]);
        assert!(right.renumber(&[1, 2]));
        assert_eq!(right.skin.iter().map(|h| h.bones[0]).collect::<Vec<_>>(), [0, 0, 1, 1]);
        assert!(!whole.renumber(&[0, 1]));
    }

    #[test]
    fn only_what_has_holes_is_cut() {
        let mut model = squares();
        model.part_holes();
        let mesh = &model.meshes[0];
        assert_eq!(mesh.indices, [0, 1, 2, 2, 1, 3, 2, 3, 4, 4, 3, 5]);
        assert_eq!(mesh.parts, [Part { indices: 0..9, material: 1 }, Part { indices: 9..12, material: 0 }]);
        assert_eq!([model.materials[0].alpha, model.materials[1].alpha], [Alpha::Cut(0.5), Alpha::Solid]);
    }

    #[test]
    fn a_picture_shown_more_than_once_shows_its_holes() {
        let mut model = squares();
        model.meshes[0].vertices.iter_mut().for_each(|v| v.uv = v.uv.map(|x| x * 3.0));
        model.part_holes();
        assert!(model.meshes[0].parts.iter().all(|p| p.material == 0), "{:?}", model.meshes[0].parts);
    }

    #[test]
    fn joined_meshes_keep_their_triangles() {
        let mut model = squares();
        let second = model.meshes[0].clone();
        model.meshes.push(second);
        model.join();
        assert_eq!(model.meshes.len(), 1);
        let mesh = &model.meshes[0];
        assert_eq!((mesh.vertices.len(), mesh.indices.len()), (12, 24));
        assert_eq!(mesh.indices[12..15], [6, 7, 8]);
        assert_eq!(mesh.parts, [Part { indices: 0..24, material: 0 }]);
    }
}
