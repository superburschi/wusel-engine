// SPDX-License-Identifier: GPL-3.0-or-later

//! How the ground looks is worked out once for each tile and kept on a page: a picture of its
//! colours and one of its bumps. What a view needs and is not there yet is painted little by
//! little; until then a page of a larger tile is seen, which is only less sharp.

use std::time::Instant;

use wusel_gpu::gpu::Gpu;

use crate::care::Care;
use crate::draw::{self, FILTER, PICTURE, STACK, bind, layout};
use crate::quick::{Known, Table};
use crate::tiles::Tile;

/// Dots of a page each way; as many of them at each edge belong to its neighbours.
const SIDE: u32 = 256;
const EDGE: u32 = 8;
/// Dots of the tile itself.
pub const DOTS: f32 = (SIDE - 2 * EDGE) as f32;
/// Sizes of a page: whole, half, a quarter; with less care only the first two.
const SIZES: [u32; 2] = [2, 3];
/// New ones for a picture, so that none takes long: on a card that cannot draw it as large as the window,
/// and otherwise. With the second number they are there in time on a fast flight, too. One of them is for
/// a page where the land has changed, if there is such a one.
const NEW: [usize; 2] = [4, 7];
/// The card is slow if it draws less than this part of the window, each way.
const SLOW: f32 = 0.8;
/// Seconds until a new one is all there.
const COMES: f32 = 0.25;

const FORMATS: [wgpu::TextureFormat; 2] = [wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureFormat::Rgba8Unorm];

/// What is needed to paint pages, the same for every land.
pub(crate) struct Kit {
    page: wgpu::RenderPipeline,
    half: wgpu::RenderPipeline,
    half_layout: wgpu::BindGroupLayout,
    pub layout: wgpu::BindGroupLayout,
    seen: wgpu::Sampler,
    soft: wgpu::Sampler,
    /// How many there are, and their sizes
    most: u32,
    sizes: u32,
    /// Parts of one that are painted with one picture each; 1: several whole ones with each
    parts: u32,
}

/// Where a tile begins on a page, how far the next field is there, and which page.
pub type On = [f32; 4];

/// What a tile shows: its own page or that of a larger one, a second one, and how much of the first.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub own: On,
    pub other: On,
    pub share: f32,
}

#[derive(Clone, Copy)]
struct Page {
    tile: Tile,
    /// When it was last needed
    seen: u32,
    /// When it was painted; None: before the first picture
    since: Option<Instant>,
    /// Since when the land looks different from it
    old: Option<u32>,
}

/// The tile on whose page this one is seen, on a map whose tile with all of it has the size `whole`. The strokes
/// on the ground go on from one repetition of the map to the next, so each has its own pages; but nobody sees that
/// on a page with a large part of the map.
pub fn painted(tile: Tile, whole: i8) -> Tile {
    if tile.size + 1 < whole { tile } else { Tile { copy: [0; 2], ..tile } }
}

/// Which pages there are; knows nothing of the card.
struct Shelf {
    pages: Vec<Page>,
    of: Table<Tile, u32>,
    most: u32,
    looks: u32,
    /// Is it the turn of a page where the land has changed, if there is only time for one?
    turn: bool,
}

/// A page that is being painted.
struct Begun {
    page: u32,
    /// Is it for a tile that has none yet?
    new: bool,
    told: Told,
    /// So many parts of it are done
    done: u32,
}

impl Shelf {
    /// The page of the smallest tile this is part of, and so many sizes larger that is.
    fn near(&self, tile: Tile, whole: i8) -> Option<(u32, i8)> {
        (0..=whole - tile.size).find_map(|up| Some((*self.of.get(&painted(tile.above(up), whole))?, up)))
    }

    /// What to paint for these, the most wanted first: up to `most`, but always the whole map if it is missing.
    fn wanted(&mut self, tiles: &[Tile], whole: i8, most: usize) -> Vec<Tile> {
        self.looks += 1;
        let first = self.of.is_empty();
        let mut wanted = Vec::new();
        for (i, tile) in tiles.iter().enumerate() {
            let near = self.near(*tile, whole);
            if let Some((page, _)) = near {
                self.pages[page as usize].seen = self.looks;
            }
            match near {
                Some((_, 0)) => (),
                // Something for a large part of the picture first, then what is finer
                Some((_, gap)) => wanted.push((-gap, i, tile.above(gap / 2))),
                None if first => wanted.push((0, i, *tile)),
                None => {
                    wanted.push((i8::MIN, i, tile.above(whole - tile.size)));
                    wanted.push((-1, i, *tile));
                }
            }
        }
        wanted.sort_by_key(|(gap, i, _)| (*gap, *i));
        let mut known = Known::default();
        let new = wanted.iter().map(|(.., tile)| painted(*tile, whole)).filter(|tile| known.insert(*tile));
        // (without a page for the whole map a part of it would be nothing)
        let whole = |tile: &Tile| tile.size == whole;
        let new: Vec<Tile> = new.collect();
        let changed = usize::from(self.pages.iter().any(|p| p.old.is_some() && p.seen == self.looks));
        let much = if first { self.most as usize } else { (most - changed).max(new.iter().filter(|t| whole(t)).count()) };
        new.into_iter().take(much).collect()
    }

    /// The land has changed on these pages.
    fn change(&mut self, on: impl Fn(&Tile) -> bool) {
        let looks = self.looks;
        self.pages.iter_mut().filter(|p| on(&p.tile)).for_each(|p| p.old = p.old.or(Some(looks)));
    }

    /// Up to so many of those that are seen, to be painted again where they are: the oldest first.
    fn again(&mut self, most: usize) -> Vec<(Tile, u32)> {
        let looks = self.looks;
        let seen = (0..).zip(&self.pages).filter(|(_, p)| p.seen == looks);
        let mut old: Vec<(u32, u32)> = seen.filter_map(|(i, p)| Some((p.old?, i))).collect();
        old.sort();
        old.truncate(most);
        let again = old.into_iter().map(|(_, i)| {
            let page = &mut self.pages[i as usize];
            page.old = None;
            (page.tile, i)
        });
        again.collect()
    }

    /// A page for this tile, which is not seen before [`Shelf::show`]: that of what was not needed for the longest time.
    fn room(&mut self, tile: Tile) -> Option<u32> {
        let page = Page { tile, seen: self.looks, since: None, old: None };
        if (self.pages.len() as u32) < self.most {
            self.pages.push(page);
            return Some(self.pages.len() as u32 - 1);
        }
        let old = (0..).zip(&self.pages).min_by_key(|(_, p)| p.seen).filter(|(_, p)| p.seen < self.looks);
        let (number, old) = old.map(|(i, p)| (i, p.tile))?;
        self.of.remove(&old);
        self.pages[number as usize] = page;
        Some(number)
    }

    /// It is painted.
    fn show(&mut self, page: u32, since: Option<Instant>) {
        self.pages[page as usize].since = since;
        self.of.insert(self.pages[page as usize].tile, page);
    }

    /// If there is only time for one: in turns one of the `wanted` and one where the land has changed; whether it is new.
    fn next(&mut self, wanted: &[Tile]) -> Option<(Tile, u32, bool)> {
        self.turn = !self.turn;
        if (self.turn || wanted.is_empty())
            && let Some((tile, page)) = self.again(1).pop()
        {
            return Some((tile, page, false));
        }
        let tile = *wanted.first()?;
        Some((tile, self.room(tile)?, true))
    }

    fn shown(&mut self, tile: Tile, whole: i8, now: Instant) -> Shown {
        let on = |page: u32, up: i8| {
            let (from, large) = (tile.from(), tile.above(up));
            let field = DOTS / SIDE as f32 / large.wide();
            let start = [0, 1].map(|i| (from[i] - large.from()[i]) * field + EDGE as f32 / SIDE as f32);
            [start[0], start[1], field, page as f32]
        };
        let Some((page, up)) = self.near(tile, whole) else {
            return Shown { own: [0.0; 4], other: [0.0; 4], share: 1.0 };
        };
        let own = on(page, up);
        let since = self.pages[page as usize].since;
        let share = since.map_or(1.0, |t| (now.duration_since(t).as_secs_f32() / COMES).min(1.0));
        let before = (share < 1.0 && tile.size + up < whole).then(|| self.near(tile.above(up + 1), whole)).flatten();
        let Some((other, more)) = before else { return Shown { own, other: own, share: 1.0 } };
        self.pages[other as usize].seen = self.looks;
        Shown { own, other: on(other, up + 1 + more), share }
    }
}

/// The pages of one land.
pub(crate) struct Pages {
    shelf: Shelf,
    pub bind: wgpu::BindGroup,
    /// Of each page and size what is painted on, and what is read for the next size
    faces: Vec<[wgpu::TextureView; 2]>,
    halves: Vec<wgpu::BindGroup>,
    /// What is told of new ones
    told: wgpu::Buffer,
    begun: Vec<Begun>,
    /// Painted for the last picture, those that were there before, too
    pub new: usize,
    /// And how many tiles were shown with the page of a larger one, because their own isn't painted yet
    pub lacking: usize,
    /// Will the next picture show other ones, or more of one that has just been painted?
    pub coming: bool,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Told {
    from: [f32; 4],
    more: [f32; 4],
}

impl Kit {
    pub fn new(device: &wgpu::Device, frame: &wgpu::BindGroupLayout, land: &wgpu::BindGroupLayout, shader: &wgpu::ShaderModule, care: &Care) -> Kit {
        let half_layout = layout(device, &[PICTURE, PICTURE, FILTER]);
        let make = |vertex, fragment, layouts: &[Option<&wgpu::BindGroupLayout>], given: &[Option<wgpu::VertexBufferLayout>]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fragment),
                layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("3d pages"),
                    bind_group_layouts: layouts,
                    immediate_size: 0,
                })),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers: given,
                },
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &FORMATS.map(|f| Some(f.into())),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let told = wgpu::VertexBufferLayout {
            array_stride: size_of::<Told>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
        };
        let sampler = |anisotropy_clamp, mipmap_filter| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("3d pages"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter,
                anisotropy_clamp,
                ..Default::default()
            })
        };
        Kit {
            page: make("vs_page", if care.pages { "fs_page" } else { "fs_page_once" }, &[Some(frame), Some(land)], &[Some(told)]),
            half: make("vs_half", "fs_half", &[Some(&half_layout)], &[]),
            half_layout,
            layout: layout(device, &[STACK, STACK, FILTER]),
            seen: sampler(care.sharp.min(8), wgpu::MipmapFilterMode::Linear),
            soft: sampler(1, wgpu::MipmapFilterMode::Nearest),
            most: care.kept.clamp(1, device.limits().max_texture_array_layers),
            sizes: SIZES[usize::from(care.pages)],
            parts: care.parts.clamp(1, SIDE),
        }
    }
}

impl Pages {
    pub fn new(gpu: &Gpu, kit: &Kit) -> Pages {
        let device = &gpu.device;
        let most = kit.most;
        let pictures = FORMATS.map(|format| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("3d pages"),
                size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: most },
                mip_level_count: kit.sizes,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        });
        let faces: Vec<[wgpu::TextureView; 2]> = (0..most)
            .flat_map(|page| (0..kit.sizes).map(move |size| (page, size)))
            .map(|(page, size)| {
                pictures.each_ref().map(|p| {
                    p.create_view(&wgpu::TextureViewDescriptor {
                        dimension: Some(wgpu::TextureViewDimension::D2),
                        base_mip_level: size,
                        mip_level_count: Some(1),
                        base_array_layer: page,
                        array_layer_count: Some(1),
                        ..Default::default()
                    })
                })
            })
            .collect();
        fn view(of: &wgpu::TextureView) -> wgpu::BindingResource<'_> {
            wgpu::BindingResource::TextureView(of)
        }
        let half = |[colour, face]: &[wgpu::TextureView; 2]| {
            bind(device, &kit.half_layout, vec![view(colour), view(face), wgpu::BindingResource::Sampler(&kit.soft)])
        };
        let all = pictures.each_ref().map(|p| p.create_view(&Default::default()));
        Pages {
            shelf: Shelf { pages: Vec::new(), of: Table::default(), most, looks: 0, turn: false },
            bind: bind(device, &kit.layout, vec![view(&all[0]), view(&all[1]), wgpu::BindingResource::Sampler(&kit.seen)]),
            halves: faces.iter().map(half).collect(),
            faces,
            told: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("3d pages"),
                size: u64::from(most) * size_of::<Told>() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            begun: Vec::new(),
            new: 0,
            lacking: 0,
            coming: false,
        }
    }

    pub fn most(&self) -> usize {
        self.shelf.most as usize
    }

    /// The land looks different on these tiles.
    pub fn change(&mut self, on: impl Fn(&Tile) -> bool) {
        self.shelf.change(on);
    }

    /// Finds pages for these tiles, the nearest first, and paints what is missing. `whole`: size of
    /// a tile with all the land. `place`: how far the map is moved for it and how large a dot is.
    /// `land`: the bind groups the shader needs. `part`: how much of the window is drawn, each way.
    pub fn show(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        kit: &Kit,
        land: [&wgpu::BindGroup; 2],
        (tiles, whole, part): (&[Tile], i8, f32),
        place: impl Fn(&Tile) -> ([f32; 2], f32),
    ) -> Vec<Shown> {
        let now = Instant::now();
        let first = self.shelf.of.is_empty();
        // (the first picture has to have all of them)
        let parts = if first { 1 } else { kit.parts };
        let next: Vec<(Tile, u32, bool)> = if parts == 1 {
            let most = NEW[usize::from(part >= SLOW)];
            let wanted = self.shelf.wanted(tiles, whole, most);
            let mut next: Vec<_> = wanted.into_iter().map_while(|t| Some((t, self.shelf.room(t)?, true))).collect();
            let again = self.shelf.again(most.saturating_sub(next.len()));
            next.extend(again.into_iter().map(|(tile, page)| (tile, page, false)));
            next
        } else {
            let wanted = self.shelf.wanted(tiles, whole, 2);
            self.begun.is_empty().then(|| self.shelf.next(&wanted)).flatten().into_iter().collect()
        };
        self.begun.extend(next.into_iter().map(|(tile, page, new)| {
            let ([x, z], dot) = place(&tile);
            let [column, row] = tile.from();
            let told = Told { from: [column, row, tile.wide(), dot], more: [x, z, EDGE as f32, DOTS] };
            Begun { page, new, told, done: 0 }
        }));
        let told: Vec<Told> = self.begun.iter().map(|b| b.told).collect();
        gpu.queue.write_buffer(&self.told, 0, bytemuck::cast_slice(&told));
        for (begun, i) in self.begun.iter_mut().zip(0..) {
            let sizes = if begun.done + 1 == parts { kit.sizes } else { 1 };
            for size in 0..sizes {
                let at = (begun.page * kit.sizes + size) as usize;
                let mut faces = self.faces[at].each_ref().map(|view| Some(draw::over(view)));
                // (one that is painted again is seen meanwhile)
                if size == 0 && (begun.done > 0 || !begun.new && parts > 1) {
                    faces.iter_mut().flatten().for_each(|face| face.ops.load = wgpu::LoadOp::Load);
                }
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("3d pages"),
                    color_attachments: &faces,
                    ..Default::default()
                });
                if size == 0 {
                    let [from, to] = [begun.done, begun.done + 1].map(|part| SIDE * part / parts);
                    pass.set_scissor_rect(0, from, SIDE, to - from);
                    pass.set_pipeline(&kit.page);
                    pass.set_bind_group(0, land[0], &[]);
                    pass.set_bind_group(1, land[1], &[]);
                    pass.set_vertex_buffer(0, self.told.slice(..));
                    pass.draw(0..3, i..i + 1);
                } else {
                    pass.set_pipeline(&kit.half);
                    pass.set_bind_group(0, &self.halves[at - 1], &[]);
                    pass.draw(0..3, 0..1);
                }
            }
            begun.done += 1;
        }
        self.new = self.begun.len();
        for done in self.begun.extract_if(.., |b| b.done == parts).filter(|b| b.new) {
            self.shelf.show(done.page, (!first).then_some(now));
        }
        self.lacking = tiles.iter().filter(|tile| !self.shelf.of.contains_key(&painted(**tile, whole))).count();
        let shown: Vec<_> = tiles.iter().map(|tile| self.shelf.shown(*tile, whole, now)).collect();
        self.coming = self.new > 0 || shown.iter().any(|tile| tile.share < 1.0);
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(size: i8, x: i32, y: i32) -> Tile {
        Tile { size, at: [x, y], copy: [0; 2] }
    }

    fn add(shelf: &mut Shelf, tile: Tile, since: Option<Instant>) {
        let page = shelf.room(tile).unwrap();
        assert!(!shelf.of.contains_key(&tile));
        shelf.show(page, since);
    }

    #[test]
    fn pages_come_and_go() {
        let mut shelf = Shelf { pages: Vec::new(), of: Table::default(), most: 12, looks: 0, turn: false };
        // The first picture gets everything at once
        let near: Vec<Tile> = (0..6).map(|i| tile(0, i, 3)).collect();
        assert_eq!(shelf.wanted(&near, 5, 4), near);
        near.iter().for_each(|t| add(&mut shelf, *t, None));
        assert!(shelf.wanted(&near, 5, 4).is_empty());
        // Elsewhere there is nothing: first the whole map, then the tiles
        let far: Vec<Tile> = (0..6).map(|i| tile(0, 20 + i, 30)).collect();
        let now = Instant::now();
        let wanted = shelf.wanted(&far, 5, 4);
        assert_eq!((wanted[0], wanted.len()), (tile(5, 0, 0), 4));
        wanted.iter().for_each(|t| add(&mut shelf, *t, Some(now)));
        let shown = shelf.shown(far[5], 5, now);
        assert_eq!((shown.own[3], shown.share), (6.0, 1.0));
        assert!((shown.own[0] - (25.0 / 32.0 * 240.0 + 8.0) / 256.0).abs() < 1e-6);
        // What is missing comes in between first
        let wanted = shelf.wanted(&far, 5, 4);
        assert_eq!(wanted[0], tile(2, 5, 7));
        // It appears slowly over what was there
        let shown = shelf.shown(far[0], 5, now);
        assert_eq!((shown.own[3], shown.other[3], shown.share), (7.0, 6.0, 0.0));
        // And takes the place of what nobody saw
        for t in wanted.into_iter().chain([tile(1, 0, 0), tile(1, 1, 0), tile(1, 2, 0)]).take(4) {
            add(&mut shelf, t, Some(now));
        }
        assert!(near.iter().any(|t| !shelf.of.contains_key(t)));
        // What is far away looks the same on every repetition of the map
        let again = [tile(4, 1, 0), tile(3, 1, 0)].map(|t| Tile { copy: [2, 1], ..t });
        assert_eq!(again.map(|t| painted(t, 5)), [tile(4, 1, 0), again[1]]);
        // Where the land changes only what is seen is painted again, where it is
        shelf.change(|t| t.size == 0);
        shelf.wanted(&far[..1], 5, 4);
        let page = shelf.of[&far[0]];
        assert_eq!(shelf.again(3), [(far[0], page)]);
        assert!(shelf.again(3).is_empty());
        assert!(shelf.of.contains_key(&far[0]) && shelf.of.len() == 12);
        // With time for one only, what is new and what has changed take turns
        shelf.change(|t| *t == far[0]);
        let wanted = shelf.wanted(&[far[0], tile(0, 9, 9)], 5, 2);
        assert_eq!([0; 3].map(|_| shelf.next(&wanted).unwrap().2), [false, true, true]);
    }
}
