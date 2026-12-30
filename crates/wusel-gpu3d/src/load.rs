// SPDX-License-Identifier: GPL-3.0-or-later

//! What goes to the card once: meshes, pictures, materials, whole models.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, Weak};

use wgpu::util::DeviceExt;
use wusel_gpu::gpu::Gpu;
use wusel_model::{Alpha, Blocks, Hold, Map, Model, Packed, Picture, Vertex};

use crate::Vec3;
use crate::crowd::Level;
use crate::draw::{Renderer, Thing};
use crate::math::{dot, sub};

/// Triangles on the card.
pub struct Mesh {
    pub(crate) vertices: wgpu::Buffer,
    pub(crate) indices: wgpu::Buffer,
    /// What its corners hang on, if it moves
    pub(crate) holds: Option<wgpu::Buffer>,
    pub count: u32,
}

/// What the numbers of a picture are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Use {
    /// Colours as a screen shows them
    Colour,
    /// Colours, and in alpha a number that has nothing to do with them
    Surface,
    /// Anything else: bumps, roughness, shade
    Numbers,
    /// Of a [`wusel_model::Suit`]: red says which stuff it is, which can't be mixed
    Stuffs,
}

/// A picture on the card, with all its smaller sizes. Beyond its edge it begins again.
#[derive(Clone)]
pub struct Texture(pub(crate) wgpu::TextureView);

/// The pictures of all models that were loaded, by their addresses: many have the same ones.
#[derive(Default)]
pub(crate) struct Album(Mutex<HashMap<(usize, Use), Page>>);

struct Page {
    /// (as long as this is here nothing else gets its address)
    picture: Weak<Picture>,
    texture: Arc<OnceLock<Texture>>,
}

impl Album {
    /// Without its sizes that are larger than `most`.
    fn texture(&self, gpu: &Gpu, picture: &Arc<Picture>, usage: Use, most: u32) -> Texture {
        let page = {
            let mut all = self.0.lock().unwrap();
            all.retain(|_, page| page.picture.strong_count() > 0);
            let new = || Page { picture: Arc::downgrade(picture), texture: Default::default() };
            all.entry((Arc::as_ptr(picture) as usize, usage)).or_insert_with(new).texture.clone()
        };
        page.get_or_init(|| Texture(upload(gpu, &[picture], usage, most).create_view(&Default::default()))).clone()
    }
}

/// Pictures for a [`wusel_model::Material`]; those it has no map for are not looked at.
#[derive(Clone, Copy, Default)]
pub struct Maps<'a> {
    pub colour: Option<&'a Texture>,
    pub normal: Option<&'a Texture>,
    pub surface: Option<&'a Texture>,
    pub shade: Option<&'a Texture>,
    pub glow: Option<&'a Texture>,
}

pub struct Material {
    /// Without its bumps, its gloss and the light of its own, and with them: see [`crate::Care::bumps`]
    binds: [wgpu::BindGroup; 2],
    pub(crate) alpha: Alpha,
    sort: Sort,
    /// How far the wind moves it
    pub(crate) sway: f32,
}

/// How much its light needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sort {
    /// Light goes through, and there are many
    Leaves,
    /// Only colour and shade
    Simple,
    /// Bumps, metal, lamps
    Full,
    /// Clothes in the colours of a suit
    Dyed,
    /// Partly in the colour of whoever it belongs to
    Owned,
}

impl Material {
    pub(crate) fn cut(&self) -> bool {
        matches!(self.alpha, Alpha::Cut(_))
    }

    /// With its `bumps` and all that, or without.
    pub(crate) fn bind(&self, bumps: bool) -> &wgpu::BindGroup {
        &self.binds[usize::from(bumps)]
    }

    pub(crate) fn sort(&self, bumps: bool) -> Sort {
        match self.sort {
            Sort::Full if !bumps => Sort::Simple,
            sort => sort,
        }
    }
}

/// A model on the card.
pub struct Loaded {
    /// All its meshes together
    mesh: Mesh,
    /// For each mesh of the model which triangles have which material
    parts: Vec<Vec<(Range<u32>, usize)>>,
    /// Middle and radius of a ball around each
    balls: Vec<(Vec3, f32)>,
    materials: Vec<Material>,
}

/// For materials without a map: nothing changes when these are multiplied.
pub(crate) struct Plain {
    white: Texture,
    level: Texture,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Look {
    colour: [f32; 4],
    glow: [f32; 3],
    cut: f32,
    rough: f32,
    metal: f32,
    /// One bit for each map that takes the second place on the pictures
    second: u32,
    through: f32,
    sway: f32,
    /// And one for each that there is, and one more for what grows
    maps: u32,
    nothing: [u32; 2],
}

/// A [`Vertex`] as the card gets it. Few and large parts: cards fetch these one by one, and that is
/// what takes longest with fine models.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Corner {
    place: [f32; 3],
    normal: [i8; 4],
    uv: [f32; 2],
    /// Half as exact
    uv2: [u16; 2],
    colour: [u8; 4],
}

impl Corner {
    fn new(v: &Vertex) -> Corner {
        let long = dot(v.normal, v.normal).sqrt().max(1e-6);
        let [x, y, z] = v.normal.map(|n| (n / long * 127.0).round() as i8);
        Corner { place: v.place, normal: [x, y, z, 0], uv: v.uv, uv2: v.uv2.map(half_float), colour: v.colour }
    }
}

/// The nearest number with 16 bits (none is as small or as large that it would need more care).
pub(crate) fn half_float(x: f32) -> u16 {
    let bits = (x.clamp(-65504.0, 65504.0).abs() * 2.0f32.powi(-112)).to_bits();
    let sign = if x < 0.0 { 0x8000 } else { 0 };
    sign | ((bits + 0x1000) >> 13).min(0x7bff) as u16
}

impl Mesh {
    /// `indices`: three for a triangle, each below the number of vertices.
    pub fn new(gpu: &Gpu, vertices: &[Vertex], indices: &[u32]) -> Mesh {
        Mesh::hanging(gpu, vertices, indices, &[])
    }

    /// One that hangs on bones, if there is a `skin`: then for each of the vertices.
    fn hanging(gpu: &Gpu, vertices: &[Vertex], indices: &[u32], skin: &[Hold]) -> Mesh {
        let buffer = |contents: &[u8], usage| {
            // (an empty buffer cannot be bound)
            let contents = if contents.is_empty() { &[0; 64] } else { contents };
            let label = Some("3d mesh");
            let of = wgpu::util::BufferInitDescriptor { label, contents, usage };
            gpu.device.create_buffer_init(&of)
        };
        let corners: Vec<Corner> = vertices.iter().map(Corner::new).collect();
        Mesh {
            vertices: buffer(bytemuck::cast_slice(&corners), wgpu::BufferUsages::VERTEX),
            indices: buffer(bytemuck::cast_slice(indices), wgpu::BufferUsages::INDEX),
            holds: (!skin.is_empty()).then(|| buffer(bytemuck::cast_slice(skin), wgpu::BufferUsages::VERTEX)),
            count: indices.len() as u32,
        }
    }
}

impl Texture {
    pub fn new(gpu: &Gpu, picture: &Picture, usage: Use) -> Texture {
        Texture(upload(gpu, &[picture], usage, u32::MAX).create_view(&Default::default()))
    }
}

/// Pictures of one size as the layers of one texture, without their sizes that are larger than `most`.
pub(crate) fn stack(gpu: &Gpu, pictures: &[&Picture], usage: Use, most: u32) -> wgpu::TextureView {
    upload(gpu, pictures, usage, most).create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

/// The middle colour of a picture, as light.
pub(crate) fn middle(picture: &Picture) -> [f32; 3] {
    let count = (picture.rgba.len() / 4).max(1) as f32;
    let table: [f32; 256] = std::array::from_fn(|i| light(i as f32 / 255.0));
    let sum = |i: usize| picture.rgba.iter().skip(i).step_by(4).map(|c| table[usize::from(*c)]).sum::<f32>();
    [0, 1, 2].map(|i| sum(i) / count)
}

/// A texture with all its smaller sizes and nothing in it.
fn empty(gpu: &Gpu, (width, height, layers): (u32, u32, u32), format: wgpu::TextureFormat) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("3d texture"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: layers },
        mip_level_count: width.max(height).max(1).ilog2() + 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

/// A picture as it is in its file, if cards know that: it needs an eighth or a quarter of the room, and nobody
/// has to make its smaller sizes.
fn packed(gpu: &Gpu, picture: &Picture, usage: Use) -> Option<wgpu::Texture> {
    use wgpu::TextureFormat::*;
    let Packed { blocks, bytes } = picture.packed.as_ref()?;
    let format = match (usage, blocks) {
        (Use::Colour | Use::Surface, Blocks::Bc1) => Bc1RgbaUnormSrgb,
        (Use::Colour | Use::Surface, Blocks::Bc2) => Bc2RgbaUnormSrgb,
        (Use::Colour | Use::Surface, Blocks::Bc3) => Bc3RgbaUnormSrgb,
        (Use::Numbers, Blocks::Bc1) => Bc1RgbaUnorm,
        (Use::Numbers, Blocks::Bc2) => Bc2RgbaUnorm,
        (Use::Numbers, Blocks::Bc3) => Bc3RgbaUnorm,
        // (their smaller sizes have mixed numbers)
        (Use::Stuffs, _) => return None,
    };
    if !gpu.device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC) {
        return None;
    }
    let texture = empty(gpu, (picture.width, picture.height, 1), format);
    for (mip_level, (w, h, at)) in (0..).zip(Packed::sizes(*blocks, (picture.width, picture.height))) {
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo { mip_level, ..texture.as_image_copy() },
            bytes.get(at)?,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w.div_ceil(4) * blocks.size() as u32), rows_per_image: None },
            // (there are only whole blocks)
            wgpu::Extent3d { width: w.next_multiple_of(4), height: h.next_multiple_of(4), depth_or_array_layers: 1 },
        );
    }
    Some(texture)
}

fn upload(gpu: &Gpu, pictures: &[&Picture], usage: Use, most: u32) -> wgpu::Texture {
    if let [picture] = pictures
        && let Some(texture) = packed(gpu, picture, usage)
    {
        return texture;
    }
    let smaller = |(width, height): (u32, u32)| ((width / 2).max(1), (height / 2).max(1));
    let whole = pictures.first().map_or((1, 1), |p| (p.width, p.height));
    let (mut size, mut less) = (whole, 0);
    while size.0.max(size.1) > most.max(1) {
        (size, less) = (smaller(size), less + 1);
    }
    let texture = empty(gpu, (size.0, size.1, pictures.len() as u32), match usage {
        Use::Colour | Use::Surface => wgpu::TextureFormat::Rgba8UnormSrgb,
        Use::Numbers | Use::Stuffs => wgpu::TextureFormat::Rgba8Unorm,
    });
    let one = |z: u32, picture: &Picture| {
        assert_eq!((picture.width, picture.height), whole, "pictures of different sizes");
        let mut size = whole;
        let mut pixels = Cow::Borrowed(&picture.rgba[..]);
        for level in 0..texture.mip_level_count() + less {
            if level > 0 {
                pixels = half(size, &pixels, usage).into();
                size = smaller(size);
            }
            let Some(mip_level) = level.checked_sub(less) else { continue };
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    mip_level,
                    origin: wgpu::Origin3d { x: 0, y: 0, z },
                    ..texture.as_image_copy()
                },
                &pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(size.0 * 4),
                    rows_per_image: None,
                },
                wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            );
        }
    };
    // (the smaller sizes of many large ones take a while)
    let numbered: Vec<(u32, &Picture)> = (0..).zip(pictures.iter().copied()).collect();
    std::thread::scope(|scope| {
        let mut parts = numbered.chunks(numbered.len().div_ceil(4).max(1));
        let first = parts.next();
        for part in parts {
            scope.spawn(|| part.iter().for_each(|(z, picture)| one(*z, picture)));
        }
        first.into_iter().flatten().for_each(|(z, picture)| one(*z, picture));
    });
    texture
}

impl Plain {
    pub fn new(gpu: &Gpu) -> Plain {
        let one = |rgba: [u8; 4]| {
            let picture = Picture::new(1, 1, rgba.into());
            Texture::new(gpu, &picture, Use::Numbers)
        };
        Plain { white: one([255; 4]), level: one([128, 128, 255, 255]) }
    }
}

impl Renderer {
    /// `grows`: is it part of something with leaves, which makes room for a viewer in the middle of it?
    pub fn material(&self, gpu: &Gpu, of: &wusel_model::Material, maps: Maps, grows: bool) -> Material {
        let less = self.looks(gpu, of, Maps { normal: None, surface: None, glow: None, ..maps }, grows, &self.simple);
        // (leaves have no flat angle one would look at them)
        let sharp = if matches!(of.alpha, Alpha::Cut(_)) { &self.simple } else { &self.repeat };
        let all = if self.care.bumps { self.looks(gpu, of, maps, grows, sharp) } else { less.clone() };
        let has_more = [of.normal_map, of.surface_map, of.glow_map].iter().any(Option::is_some) || of.glow != [0.0; 3];
        let sort = match (of.through > 0.0, has_more || of.metal > 0.0) {
            _ if of.dyed => Sort::Dyed,
            _ if of.owned => Sort::Owned,
            (true, _) => Sort::Leaves,
            (_, true) => Sort::Full,
            _ => Sort::Simple,
        };
        Material { binds: [less, all], alpha: of.alpha, sort, sway: of.sway }
    }

    /// What the shader gets for it.
    fn looks(&self, gpu: &Gpu, of: &wusel_model::Material, maps: Maps, grows: bool, sharp: &wgpu::Sampler) -> wgpu::BindGroup {
        let all = [
            (of.colour_map, maps.colour, &self.plain.white),
            (of.normal_map, maps.normal, &self.plain.level),
            (of.surface_map, maps.surface, &self.plain.white),
            (of.shade_map, maps.shade, &self.plain.white),
            (of.glow_map, maps.glow, &self.plain.white),
        ];
        let second = |map: Option<Map>| u32::from(map.is_some_and(|m| m.second));
        let look = Look {
            colour: of.colour,
            glow: of.glow,
            cut: if let Alpha::Cut(cut) = of.alpha { cut } else { 0.0 },
            rough: of.rough,
            metal: of.metal,
            second: (0..).zip(&all).map(|(i, (map, ..))| second(*map) << i).sum(),
            through: of.through,
            sway: of.sway,
            maps: (0..).zip(&all).map(|(i, (map, texture, _))| u32::from(map.is_some() && texture.is_some()) << i).sum::<u32>() | u32::from(grows) << 5,
            nothing: [0; 2],
        };
        let look = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("3d material"),
            contents: bytemuck::bytes_of(&look),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let mut entries = vec![
            wgpu::BindGroupEntry { binding: 0, resource: look.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sharp) },
        ];
        for (binding, (map, texture, plain)) in (2..).zip(all) {
            let texture = texture.filter(|_| map.is_some()).unwrap_or(plain);
            let resource = wgpu::BindingResource::TextureView(&texture.0);
            entries.push(wgpu::BindGroupEntry { binding, resource });
        }
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("3d material"),
            layout: &self.material_layout,
            entries: &entries,
        })
    }

    pub fn load(&self, gpu: &Gpu, model: &Model) -> Loaded {
        let mut textures = HashMap::new();
        for m in &model.materials {
            let more = [(m.glow_map, Use::Colour), (m.normal_map, Use::Numbers), (m.surface_map, Use::Numbers)];
            // (nobody looks at them otherwise)
            let more = more.into_iter().filter(|_| self.care.bumps);
            for (map, usage) in [(m.colour_map, colours_of(m)), (m.shade_map, Use::Numbers)].into_iter().chain(more) {
                let Some(map) = map else { continue };
                if let Some(picture) = model.pictures.get(map.picture) {
                    let texture = textures.entry((map.picture, usage));
                    texture.or_insert_with(|| self.album.texture(gpu, picture, usage, self.care.paint));
                }
            }
        }
        let texture = |map: Option<Map>, usage| textures.get(&(map?.picture, usage));
        let grows = model.materials.iter().any(|m| m.through > 0.0);
        let material = |m: &wusel_model::Material| {
            let maps = Maps {
                colour: texture(m.colour_map, colours_of(m)),
                normal: texture(m.normal_map, Use::Numbers),
                surface: texture(m.surface_map, Use::Numbers),
                shade: texture(m.shade_map, Use::Numbers),
                glow: texture(m.glow_map, Use::Colour),
            };
            self.material(gpu, m, maps, grows)
        };
        let materials: Vec<Material> = model.materials.iter().map(material).collect();
        let (mut vertices, mut indices, mut parts, mut skin) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let moves = model.meshes.iter().any(|m| !m.skin.is_empty());
        for mesh in &model.meshes {
            if moves {
                skin.extend_from_slice(&mesh.skin);
                skin.resize(vertices.len() + mesh.vertices.len(), Hold::default());
            }
            let (corner, from) = (vertices.len() as u32, indices.len() as u32);
            vertices.extend_from_slice(&mesh.vertices);
            indices.extend(mesh.indices.iter().map(|i| i + corner));
            let of = mesh.parts.iter().filter(|p| p.material < materials.len());
            parts.push(of.map(|p| (p.indices.start + from..p.indices.end + from, p.material)).collect());
        }
        let balls = model.meshes.iter().map(ball).collect();
        Loaded { mesh: Mesh::hanging(gpu, &vertices, &indices, &skin), parts, balls, materials }
    }
}

/// What the colour map of a material has.
fn colours_of(material: &wusel_model::Material) -> Use {
    match material {
        m if m.dyed => Use::Stuffs,
        m if m.owned => Use::Surface,
        _ => Use::Colour,
    }
}

/// Middle and radius of a ball around it all.
fn ball(mesh: &wusel_model::Mesh) -> (Vec3, f32) {
    let places = || mesh.vertices.iter().map(|v| v.place);
    let middle = [0, 1, 2].map(|i| {
        let along = || places().map(|p| p[i]);
        if mesh.vertices.is_empty() { 0.0 } else { (along().fold(f32::MAX, f32::min) + along().fold(f32::MIN, f32::max)) / 2.0 }
    });
    let far = |p| {
        let to = sub(p, middle);
        dot(to, to)
    };
    (middle, places().map(far).fold(1e-6, f32::max).sqrt())
}

impl Loaded {
    /// Middle and radius of a ball around a mesh.
    pub fn ball(&self, number: usize) -> (Vec3, f32) {
        self.balls[number]
    }

    /// Is there something in its owner's colour? (Pictures of it would not have that.)
    pub(crate) fn is_owned(&self) -> bool {
        self.materials.iter().any(|m| m.sort == Sort::Owned)
    }

    /// What a level shows of it in all these places.
    pub(crate) fn look(&self, level: Level, places: Range<u32>, away: u8) -> impl Iterator<Item = Thing<'_>> {
        let of = move |mesh, solid| self.mesh(mesh, places.clone(), away).filter(move |t| (t.material.alpha == Alpha::Solid) == solid);
        of(level.solid, true).chain(of(level.leaves, false))
    }

    /// One mesh of it in all these places; `away` as in [`Level`].
    pub(crate) fn mesh(&self, number: usize, places: Range<u32>, away: u8) -> impl Iterator<Item = Thing<'_>> {
        self.parts[number].iter().map(move |(part, material)| Thing {
            mesh: &self.mesh,
            part: part.clone(),
            material: &self.materials[*material],
            places: places.clone(),
            away,
        })
    }
}

/// Light of a screen's colour.
pub(crate) fn light(colour: f32) -> f32 {
    if colour <= 0.04045 { colour / 12.92 } else { ((colour + 0.055) / 1.055).powf(2.4) }
}

/// Steps between dark and bright for which it is known what a screen makes of them.
const STEPS: usize = 1 << 14;
/// Parts of such a step that light is counted in.
const PARTS: u32 = 1 << 10;

/// The other way round, as a byte, for light in [`PARTS`] of [`STEPS`].
fn screen(light: u32) -> u8 {
    static TABLE: LazyLock<Vec<u8>> = LazyLock::new(|| {
        let of = |light: f32| if light <= 0.003_130_8 { light * 12.92 } else { 1.055 * light.powf(1.0 / 2.4) - 0.055 };
        (0..=STEPS).map(|i| (of(i as f32 / STEPS as f32) * 255.0).round() as u8).collect()
    });
    TABLE[((light + PARTS / 2) / PARTS) as usize]
}

/// The picture at half the size: the middle of the light, not of the numbers. Clear pixels give
/// no colour to their neighbours.
fn half((width, height): (u32, u32), rgba: &[u8], usage: Use) -> Vec<u8> {
    static LIGHT: LazyLock<[u32; 256]> = LazyLock::new(|| {
        std::array::from_fn(|i| (light(i as f32 / 255.0) * STEPS as f32 * PARTS as f32).round() as u32)
    });
    let (w, h) = (width as usize, height as usize);
    let table = &*LIGHT;
    let mut out = Vec::with_capacity(rgba.len() / 4 + 4);
    for y in 0..(h / 2).max(1) {
        let rows = [2 * y, 2 * y + 1].map(|y| &rgba[y.min(h - 1) * w * 4..][..w * 4]);
        for x in 0..(w / 2).max(1) {
            let [left, right] = [2 * x, 2 * x + 1].map(|x| x.min(w - 1) * 4);
            let pixel = |row: &[u8], at: usize| [row[at], row[at + 1], row[at + 2], row[at + 3]];
            let four = [pixel(rows[0], left), pixel(rows[0], right), pixel(rows[1], left), pixel(rows[1], right)];
            let mean = |i: usize| ((four.iter().map(|p| u32::from(p[i])).sum::<u32>() + 2) / 4) as u8;
            if usage == Use::Stuffs {
                // Which most of them have, and how that is there
                let many = |stuff: u8| four.iter().filter(|p| p[0] == stuff).count();
                let most = four.iter().map(|p| p[0]).max_by_key(|&s| (s > 0, many(s))).unwrap_or(0);
                let mean = |i: usize| {
                    let sum: u32 = four.iter().filter(|p| p[0] == most).map(|p| u32::from(p[i])).sum();
                    ((sum + many(most) as u32 / 2) / many(most) as u32) as u8
                };
                out.extend([most, mean(1), mean(2), mean(3)]);
                continue;
            }
            // (where all have as much of it, which is so nearly everywhere, that makes no difference)
            let alike = usage == Use::Surface || four.iter().all(|p| p[3] == four[0][3]);
            let clear: u32 = four.iter().map(|p| u32::from(p[3])).sum();
            let of = |i: usize| match usage {
                Use::Numbers if alike => mean(i),
                Use::Numbers => ((four.iter().map(|p| u32::from(p[i]) * u32::from(p[3])).sum::<u32>() + clear / 2) / clear) as u8,
                _ if alike => screen(four.iter().map(|p| table[usize::from(p[i])]).sum::<u32>() / 4),
                _ => {
                    let sum: u64 = four.iter().map(|p| u64::from(table[usize::from(p[i])]) * u64::from(p[3])).sum();
                    screen((sum / u64::from(clear)) as u32)
                }
            };
            out.extend([of(0), of(1), of(2), mean(3)]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_with_half_the_bits() {
        let cases = [(0.0, 0), (1.0, 0x3c00), (-2.0, 0xc000), (0.5, 0x3800), (65504.0, 0x7bff), (1e9, 0x7bff), (0.333_333, 0x3555)];
        for (x, half) in cases {
            assert_eq!(half_float(x), half, "{x}");
        }
    }

    #[test]
    fn half_the_size() {
        let picture = [[200, 0, 0, 255], [0, 200, 0, 0], [100, 0, 0, 255], [0, 0, 0, 0]].concat();
        assert_eq!(half((2, 2), &picture, Use::Numbers), [150, 0, 0, 128]);
        assert_eq!(half((1, 4), &[8; 16], Use::Colour), [8; 8]);
        assert_eq!(half((3, 1), &[8; 12], Use::Numbers), [8; 4]);
        // Most have the third stuff; nothing is not one
        let picture = [[3, 100, 0, 255], [5, 0, 0, 0], [3, 200, 20, 55], [0; 4]].concat();
        assert_eq!(half((2, 2), &picture, Use::Stuffs), [3, 150, 10, 155]);
        assert_eq!(half((2, 1), &[0, 0, 0, 0, 7, 8, 9, 10], Use::Stuffs), [7, 8, 9, 10]);
        // Half of the pixels white: half of the light, which is a bright grey on the screen
        let picture = [[255; 4], [0, 0, 0, 255]].concat();
        assert_eq!(half((2, 1), &picture, Use::Colour), [188, 188, 188, 255]);
    }
}
