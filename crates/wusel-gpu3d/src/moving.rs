// SPDX-License-Identifier: GPL-3.0-or-later

//! What moves: people with what they carry, animals, doors, wheels. All of their poses lie on the
//! card; for each picture it is only told who is where in which one. Those that are large in the
//! picture get poses of their own, in between, so nothing jerks close by.

use std::ops::Range;
use std::sync::Arc;

use wusel_gpu::gpu::Gpu;
use wusel_land::Shape;
use wusel_model::{Affine, Alpha, Bone, Clip, Model, Picture, Suit, coarser};

use crate::crowd::Level;
use crate::draw::{self, Place, Renderer, Thing};
use crate::load::{Loaded, Texture, Use, half_float};
use crate::math::{Vec3, add, dot, sub, times};
use crate::span::Span;
use crate::{Suns, View, land};

/// Bones beside each other on the card, as `draw.wgsl` has it.
const WIDE: usize = 512;
/// Pixels for each: the rows of its matrix.
const ROWS: usize = 3;
/// So many rows of bones are there for poses that are made for one picture.
const OWN: usize = 96;
/// Marks the numbers of those bones.
const IS_OWN: usize = 1 << 31;
/// Suits beside each other.
const SUITS: usize = 16;

/// Whoever is larger than this gets poses in between: the radius in pixels.
const SMOOTH: f32 = 18.0;
/// Who is smaller than this is lit at the corners only.
const FAR: f32 = 12.0;
/// And what is smaller than this is not to be seen.
pub const LEAST: f32 = 0.6;
/// A triangle covers at most so many pixels, or a finer level is taken: people have small eyes.
const LARGEST: f32 = 1.0;
/// How something may be drawn at each level: close by, far away, cut.
const WAYS: usize = 3;
/// How [`Thing::away`] says the last one.
pub(crate) const CUT: u8 = 3;
/// No level has less triangles than this.
const FEWEST: usize = 100;

/// So many bones there must be for everything in it to hang on one.
fn needed(mesh: &wusel_model::Mesh) -> usize {
    let held = mesh.skin.iter().flat_map(|h| h.bones.into_iter().zip(h.parts)).filter(|h| h.1 > 0);
    held.map(|h| usize::from(h.0) + 1).max().unwrap_or(1)
}

/// How far something of a mesh is from the bone it hangs on.
fn reach(mesh: &wusel_model::Mesh, bones: &[Bone]) -> f32 {
    let far = |(v, h): (&wusel_model::Vertex, &wusel_model::Hold)| {
        let own = bones.get(usize::from(h.bones[0])).map_or(v.place, |b| b.unbind.point(v.place));
        dot(own, own)
    };
    mesh.vertices.iter().zip(&mesh.skin).map(far).fold(0.0, f32::max).sqrt()
}

/// Something that can move, on the card.
pub struct Figure {
    model: Arc<Loaded>,
    levels: Vec<Level>,
    /// How many bones a pose needs for it
    bones: usize,
    /// If it is a part of something that stands still: the radius of a ball around the whole, and
    /// with how many pixels for it that is only a picture, which shows the part, too
    whole: Option<(f32, f32)>,
    /// While it stands in the middle
    radius: f32,
    /// How far something of it is from the bone it hangs on
    reach: f32,
}

/// A movement, for the card.
#[derive(Clone, Copy)]
pub struct Moves<'a> {
    pub clip: &'a Clip,
    /// The same as the clip was made for
    pub bones: &'a [Bone],
    /// Bones that other things hang on: they get the numbers after those of all bones
    pub grips: &'a [usize],
    /// Does it begin again at its end?
    pub round: bool,
}

/// A movement on the card.
struct Baked {
    /// Number of its first bone, and how many each pose has
    first: usize,
    stride: usize,
    /// From the first to the last pose
    steps: usize,
    seconds: f32,
    round: bool,
    /// A ball around the bones of all poses
    ball: (Vec3, f32),
}

/// A moment of a movement.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Step {
    pub clip: usize,
    /// Seconds since it began. What goes round may have any number
    pub time: f32,
}

/// Somebody or something that moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mover {
    pub figure: usize,
    /// For people the tint is their owner's colour: see [`Place::owned`]
    pub place: Place,
    pub step: Step,
    /// What it did before, as long as something of that is left (from 0 to 1)
    pub before: Option<(Step, f32)>,
    /// Which clothes
    pub suit: usize,
    /// What hangs on the first grip: a figure
    pub holds: Option<usize>,
    /// How far it leans over to its own east and to its own south, as angles: ships in the waves,
    /// a tree that falls. Goes up to lying flat
    pub lean: [f32; 2],
    /// Only a part of it is there, as of a house that is being built
    pub cut: Option<Cut>,
}

/// What is missing of something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cut {
    /// All that is higher in the world than this
    Above(f32),
    /// Or lower
    Below(f32),
}

impl Mover {
    pub fn new(figure: usize, place: Place, step: Step) -> Mover {
        Mover { figure, place, step, before: None, suit: 0, holds: None, lean: [0.0; 2], cut: None }
    }
}

/// One of them, as the card gets it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Stand {
    place: Place,
    /// Number of its pose's first bone
    pose: u32,
    /// Or the height from which on it is cut off, as the bits of an `f32`: then the tint's alpha tells
    /// on which side
    suit: u32,
}

/// Everything that moves. Clip 0 is none: it stays as its model is, whatever it hangs on.
pub struct Moving {
    figures: Vec<Figure>,
    /// For each figure the number of its first list
    first: Vec<usize>,
    clips: Vec<Baked>,
    /// How far anything of anybody is from their place at most, if they are of their usual size
    most: f32,
    poses: Vec<Affine>,
    bind: wgpu::BindGroup,
    /// Poses for this picture alone, and where the card has them
    own: Vec<Affine>,
    table: wgpu::Texture,
    /// How many of them
    made: usize,
    /// For the picture and the fine one of the sun: a list for each level of each figure close by, far
    /// away, and cut
    lists: [Vec<Vec<Stand>>; 2],
    stands: Vec<Stand>,
    ranges: [Vec<(usize, Range<u32>)>; 2],
    buffer: Option<wgpu::Buffer>,
}

impl Figure {
    /// A model of one mesh; `finest`: with so many triangles at most.
    pub fn new(gpu: &Gpu, renderer: &Renderer, model: &Model, finest: usize) -> Figure {
        let mut model = model.clone();
        model.join();
        let (reach, bones) = (reach(&model.meshes[0], &model.bones), needed(&model.meshes[0]));
        let count = |m: &wusel_model::Mesh| m.indices.len() / 3;
        if count(&model.meshes[0]) > finest {
            model.meshes[0] = coarser(&model.meshes[0], finest);
        }
        while let Some(last) = model.meshes.last().filter(|m| count(m) / 2 >= FEWEST) {
            let next = coarser(last, count(last) / 2);
            // (some can't be made coarser)
            if count(&next) * 4 > count(last) * 3 {
                break;
            }
            model.meshes.push(next);
        }
        let level = |(i, m): (usize, &wusel_model::Mesh)| {
            let most = if i > 0 { (LARGEST * count(m) as f32 / 2.8).sqrt() } else { f32::MAX };
            Level { leaves: i, solid: i, most, away: 0 }
        };
        let levels = model.meshes.iter().enumerate().map(level).collect();
        let model = renderer.load(gpu, &model);
        Figure { radius: model.ball(0).1, model: model.into(), levels, bones, whole: None, reach }
    }

    /// Something that mostly stands still ([`crate::crowd::Kind`]) while it moves as a whole: a tree
    /// that falls, a house that is being built. Its model has to hang on bone 0. `radius`: how far
    /// anything of it is from its place.
    pub fn of(loaded: &Arc<Loaded>, levels: Vec<Level>, radius: f32) -> Figure {
        Figure { model: loaded.clone(), levels, bones: 1, whole: None, radius, reach: radius }
    }

    /// A part of something that stands still, as a door is one of a house: `mesh` of `model`, which hangs
    /// on `bones`. It is there as long as the whole, mesh number `painted`, is more than a picture;
    /// that is so from `stamps` pixels on ([`crate::Kind::stamps`]).
    pub fn part(model: &Model, loaded: &Arc<Loaded>, mesh: usize, bones: &[Bone], (painted, stamps): (usize, f32)) -> Figure {
        Figure {
            radius: loaded.ball(mesh).1,
            model: loaded.clone(),
            levels: vec![Level { leaves: mesh, solid: mesh, most: f32::MAX, away: 0 }],
            bones: needed(&model.meshes[mesh]),
            whole: Some((loaded.ball(painted).1, stamps)),
            reach: reach(&model.meshes[mesh], bones),
        }
    }
}

/// A ball around places.
fn ball(places: impl Iterator<Item = Vec3> + Clone) -> (Vec3, f32) {
    let middle = [0, 1, 2].map(|i| {
        let along = || places.clone().map(|p| p[i]);
        (along().fold(f32::MAX, f32::min) + along().fold(f32::MIN, f32::max)) / 2.0
    });
    let far = |p| dot(sub(p, middle), sub(p, middle));
    (middle, places.clone().map(far).fold(0.0, f32::max).sqrt())
}

impl Baked {
    /// The poses before and after a moment, and how far it is on the way.
    fn at(&self, time: f32) -> (usize, usize, f32) {
        if self.steps == 0 {
            return (0, 0, 0.0);
        }
        let part = time / self.seconds;
        let part = if self.round { part.rem_euclid(1.0) } else { part.clamp(0.0, 1.0) };
        let step = part * self.steps as f32;
        let from = (step as usize).min(self.steps - 1);
        (from, from + 1, step - from as f32)
    }

    fn pose<'a>(&self, all: &'a [Affine], step: usize) -> &'a [Affine] {
        &all[self.first + step * self.stride..][..self.stride]
    }
}

impl Moving {
    /// The clip with number n of the caller has n + 1 here.
    pub fn new(gpu: &Gpu, renderer: &Renderer, figures: Vec<Figure>, clips: &[Moves], suits: &[Suit]) -> Moving {
        let mut poses = vec![Affine::ONE; 256];
        let still = Baked { first: 0, stride: 256, steps: 0, seconds: 0.0, round: false, ball: ([0.0; 3], 0.0) };
        let mut baked = vec![still];
        for Moves { clip, bones, grips, round } in clips {
            let first = poses.len();
            for step in 0..=clip.steps() {
                let pose = clip.pose(step);
                poses.extend(pose.iter().zip(*bones).map(|(at, bone)| at.of(&bone.unbind)));
                poses.extend(grips.iter().map(|g| pose[*g]));
            }
            baked.push(Baked {
                first,
                stride: clip.bones + grips.len(),
                steps: clip.steps(),
                seconds: clip.seconds,
                round: *round,
                ball: ball(clip.poses.iter().map(|at| at.point([0.0; 3]))),
            });
        }
        poses.resize(poses.len().next_multiple_of(WIDE), Affine::ONE);
        // Half as exact, which is enough for everybody who is not close: there are many
        let baked_table = table(gpu, poses.len() / WIDE, wgpu::TextureFormat::Rgba16Float);
        for (rows, row) in poses.chunks(WIDE * 64).zip((0..).step_by(64)) {
            let halves: Vec<u16> = rows.iter().flat_map(|at| bytemuck::cast::<_, [f32; 12]>(*at)).map(half_float).collect();
            write(gpu, &baked_table, row, bytemuck::cast_slice(&halves));
        }
        let table = table(gpu, OWN, wgpu::TextureFormat::Rgba32Float);
        let (view, own) = (baked_table.create_view(&Default::default()), table.create_view(&Default::default()));
        let dyes = dyes(gpu, suits);
        let resources = [&view, &dyes.0, &own].map(wgpu::BindingResource::TextureView).to_vec();
        let bind = draw::bind(&gpu.device, &renderer.moving_layout, resources);
        let mut all = 0;
        let first = figures.iter().map(|f| {
            all += WAYS * f.levels.len();
            all - WAYS * f.levels.len()
        });
        let first = first.collect();
        let most = |all: &mut dyn Iterator<Item = f32>| all.fold(0.0, f32::max);
        let far = most(&mut baked.iter().map(|b| dot(b.ball.0, b.ball.0).sqrt() + b.ball.1));
        Moving {
            first,
            most: far + most(&mut figures.iter().map(|f| f.reach)),
            lists: std::array::from_fn(|_| vec![Vec::new(); all]),
            figures,
            clips: baked,
            poses,
            bind,
            own: Vec::new(),
            table,
            made: 0,
            stands: Vec::new(),
            ranges: Default::default(),
            buffer: None,
        }
    }

    /// How large a figure is: the radius of a ball around it.
    pub fn radius(&self, figure: usize) -> f32 {
        self.figures[figure].radius
    }

    /// How long a clip takes, by its number here.
    pub fn seconds(&self, clip: usize) -> f32 {
        self.clips[clip].seconds
    }

    /// Finds out which of them this view shows, at most `far` away, in a picture `high` pixels high, and
    /// who throws a shadow into it.
    pub fn look(&mut self, gpu: &Gpu, all: &[Mover], (shape, view, suns): (&Shape, &View, &Suns), far: f32, high: f32) {
        self.lists.iter_mut().flatten().for_each(Vec::clear);
        self.own.clear();
        self.made = 0;
        let (edges, pixel, sun) = (view.edges(), view.pixel(high), &suns.all[0]);
        let balls = all.iter().map(|m| (m.place.at, self.most * m.place.size));
        let rounds = Span::new(balls).rounds(shape, view, &suns.all[..1], far);
        let (at, far) = view.reach(far);
        for mover in all {
            let Place { at: stands, size, turn, .. } = mover.place;
            let (figure, clip) = (&self.figures[mover.figure], &self.clips[mover.step.clip]);
            let held = mover.holds.map(|h| &self.figures[h]);
            let reach = figure.reach.max(held.map_or(0.0, |f| f.reach));
            let middle = add(stands, times(turned(clip.ball.0, turn), size));
            let radius = (clip.ball.1 + reach) * size;
            let mut pose = None;
            for land::Round { moved: [x, z], .. } in &rounds {
                let to = |[a, y, b]: Vec3| [a + x, y, b + z];
                let ball = to(middle);
                let (east, south, room) = (ball[0] - at[0], ball[2] - at[2], far + radius);
                if east * east + south * south > room * room {
                    continue;
                }
                let dot = pixel * view.distance(ball, 0.0);
                // (measured as [`crate::Crowd`] does it)
                let pictured = figure.whole.is_some_and(|(radius, most)| radius * size <= most * pixel * view.distance(to(stands), 0.0));
                let seen = !pictured && edges.see(ball, radius) && figure.radius * size > LEAST * dot;
                let shades = sun.new && figure.radius * size > LEAST * sun.pixel && sun.hits(ball, radius);
                if !seen && !shades {
                    continue;
                }
                let smooth = seen && figure.radius * size > SMOOTH * dot;
                let pose = *pose.get_or_insert_with(|| {
                    let bones = figure.bones.max(held.map_or(0, |f| f.bones));
                    let own = smooth || (mover.lean != [0.0; 2] && self.own.len() < OWN * WIDE);
                    let own = if own { mixed(&self.clips, &self.poses, &mut self.own, mover, bones) } else { None };
                    self.made += usize::from(own.is_some());
                    own.unwrap_or_else(|| {
                        let (from, to, part) = clip.at(mover.step.time);
                        clip.first + if part < 0.5 { from } else { to } * clip.stride
                    })
                });
                let place = Place { at: to(stands), ..mover.place };
                let stand = |place: Place, suit| match mover.cut {
                    None => Stand { place, pose: pose as u32, suit },
                    Some(Cut::Above(y)) => Stand { place, pose: pose as u32, suit: y.to_bits() },
                    Some(Cut::Below(y)) => Stand { place: place.other(), pose: pose as u32, suit: y.to_bits() },
                };
                let own = Some((mover.figure, stand(place, mover.suit as u32)));
                let held = mover.holds.map(|h| (h, stand(place.plain(), 0)));
                for (number, stand) in own.into_iter().chain(held) {
                    let of = &self.figures[number];
                    let mut put = |picture: usize, pixels: f32| {
                        if pixels > LEAST {
                            let level = of.levels.iter().rposition(|l| pixels <= l.most).unwrap_or(0);
                            let way = if mover.cut.is_some() { 2 } else { usize::from(pixels < FAR && of.whole.is_none()) };
                            self.lists[picture][self.first[number] + WAYS * level + way].push(stand);
                        }
                    };
                    if seen {
                        put(0, of.radius * size / dot);
                    }
                    if shades {
                        // Its shadow is not finer than the picture
                        put(1, of.radius * size / sun.pixel.max(dot) / 2.0);
                    }
                }
            }
        }
        self.stands.clear();
        for (lists, ranges) in self.lists.iter().zip(&mut self.ranges) {
            ranges.clear();
            for (number, list) in lists.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
                let from = self.stands.len() as u32;
                self.stands.extend_from_slice(list);
                ranges.push((number, from..self.stands.len() as u32));
            }
        }
        self.write(gpu);
    }

    fn write(&mut self, gpu: &Gpu) {
        if !self.own.is_empty() {
            self.own.resize(self.own.len().next_multiple_of(WIDE), Affine::ONE);
            write(gpu, &self.table, 0, bytemuck::cast_slice(&self.own));
        }
        draw::write(gpu, &mut self.buffer, "3d moving", bytemuck::cast_slice(&self.stands));
    }

    /// Makes a pass ready for [`Moving::things`]; no if there are none.
    pub(crate) fn begin(&self, pass: &mut wgpu::RenderPass<'_>, picture: usize) -> bool {
        let Some(buffer) = self.buffer.as_ref().filter(|_| !self.ranges[picture].is_empty()) else { return false };
        pass.set_bind_group(2, &self.bind, &[]);
        pass.set_vertex_buffer(1, buffer.slice(..));
        true
    }

    /// 0: what is in the picture, 1: in the fine one of the sun.
    pub(crate) fn things(&self, picture: usize) -> Vec<Thing<'_>> {
        let one = |(number, places): &(usize, Range<u32>)| {
            let figure = self.first.partition_point(|f| f <= number) - 1;
            let list = number - self.first[figure];
            let of = &self.figures[figure];
            let level = of.levels[list / WAYS];
            of.model.look(level, places.clone(), [level.away, 2, CUT][list % WAYS])
        };
        self.ranges[picture].iter().flat_map(one).collect()
    }

    /// How many are in the last picture and how many triangles they have, and the triangles for the sun;
    /// then how many got poses of their own.
    pub fn count(&self) -> [usize; 4] {
        let sum = |picture, of: fn(&Thing) -> usize| self.things(picture).iter().map(of).sum::<usize>();
        let triangles = |t: &Thing| t.part.len() / 3 * t.places.len();
        [sum(0, |t| t.places.len()), sum(0, triangles), sum(1, triangles), self.made]
    }
}

fn turned([x, y, z]: Vec3, turn: f32) -> Vec3 {
    let (s, c) = turn.sin_cos();
    [x * c - z * s, y, x * s + z * c]
}

/// Leaning over to the east and to the south, as angles: around the foot.
fn leaning([east, south]: [f32; 2]) -> Affine {
    let angle = east.hypot(south);
    let (s, c) = (angle / 2.0).sin_cos();
    let part = if angle > 0.0 { s / angle } else { 0.0 };
    Affine::turn([south * part, 0.0, -east * part, c])
}

/// A pose between two, and between what somebody did before and does now, and leaning over; so many
/// `bones` of it. None if there is nothing between, or if there is no room left.
fn mixed(clips: &[Baked], poses: &[Affine], own: &mut Vec<Affine>, mover: &Mover, bones: usize) -> Option<usize> {
    let clip = &clips[mover.step.clip];
    let (bones, leans) = (bones.min(clip.stride), mover.lean != [0.0; 2]);
    let before = mover.before.filter(|(step, left)| *left > 0.0 && clips[step.clip].stride == clip.stride);
    let (from, to, part) = clip.at(mover.step.time);
    if before.is_none() && !leans && clip.steps == 0 {
        return None;
    }
    let first = own.len();
    if first + bones > OWN * WIDE {
        return None;
    }
    own.extend(clip.pose(poses, from).iter().zip(clip.pose(poses, to)).take(bones).map(|(a, b)| a.mixed(b, part)));
    if let Some((step, left)) = before {
        let last = &clips[step.clip];
        let (from, to, part) = last.at(step.time);
        let was = last.pose(poses, from).iter().zip(last.pose(poses, to)).map(|(a, b)| a.mixed(b, part));
        own[first..].iter_mut().zip(was).for_each(|(now, was)| *now = now.mixed(&was, left));
    }
    if leans {
        let lean = leaning(mover.lean);
        own[first..].iter_mut().for_each(|at| *at = lean.of(at));
    }
    Some(IS_OWN + first)
}

/// A table for so many rows of bones.
fn table(gpu: &Gpu, rows: usize, format: wgpu::TextureFormat) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("3d poses"),
        size: wgpu::Extent3d { width: (WIDE * ROWS) as u32, height: rows as u32, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

/// Whole rows of bones, from a row on.
fn write(gpu: &Gpu, table: &wgpu::Texture, row: u32, poses: &[u8]) {
    let origin = wgpu::Origin3d { x: 0, y: row, z: 0 };
    let width = (WIDE * ROWS) as u32;
    let wide = width * table.format().block_copy_size(None).unwrap_or(16);
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo { origin, ..table.as_image_copy() },
        poses,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide), rows_per_image: None },
        wgpu::Extent3d { width, height: poses.len() as u32 / wide, depth_or_array_layers: 1 },
    );
}

/// All suits in one picture.
fn dyes(gpu: &Gpu, suits: &[Suit]) -> Texture {
    let (width, height) = (SUITS * 16, suits.len().div_ceil(SUITS).max(1) * 16);
    let mut rgba = vec![255; width * height * 4];
    for (number, suit) in suits.iter().enumerate() {
        for (stuff, shades) in suit.0.iter().enumerate() {
            let at = ((number / SUITS * 16 + stuff) * width + number % SUITS * 16) * 4;
            rgba[at..at + 64].copy_from_slice(shades.as_flattened());
        }
    }
    Texture::new(gpu, &Picture::new(width as u32, height as u32, rgba), Use::Colour)
}

impl Place {
    /// Somebody's, whose colour this is as a screen shows it: clothes, flags and sails have it, everything
    /// else of it stays as it is. (The last number says so, see `painted` in `draw.wgsl`.)
    pub fn owned(self, [r, g, b]: [u8; 3]) -> Place {
        Place { tint: [r, g, b, 127], ..self }
    }

    fn plain(self) -> Place {
        Place { tint: [128; 4], ..self }
    }

    /// For [`Cut::Below`].
    fn other(self) -> Place {
        let [r, g, b, last] = self.tint;
        // (whether snow lies on it or it has withered is still told)
        let told = if matches!(last, 129 | 130) { last - 128 } else { 0 };
        Place { tint: [r, g, b, told], ..self }
    }
}

/// Is there anything to see through or that has holes? (For whoever chooses what may move.)
pub fn is_solid(model: &Model) -> bool {
    model.materials.iter().all(|m| m.alpha == Alpha::Solid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_of_clips() {
        let clip = |round| Baked { first: 0, stride: 1, steps: 4, seconds: 2.0, round, ball: ([0.0; 3], 0.0) };
        assert_eq!(clip(true).at(0.75), (1, 2, 0.5));
        assert_eq!(clip(true).at(2.25), (0, 1, 0.5));
        assert_eq!(clip(true).at(-0.5), (3, 4, 0.0));
        assert_eq!(clip(false).at(9.0), (3, 4, 1.0));
        assert_eq!(clip(false).at(-1.0), (0, 1, 0.0));
    }

    #[test]
    fn poses_in_between() {
        let at = |x: f32| Affine::place([x, 0.0, 0.0]);
        let poses = [0.0, 1.0, 2.0, 10.0].map(at);
        let clip = |first, steps| Baked { first, stride: 1, steps, seconds: steps as f32, round: false, ball: ([0.0; 3], 0.0) };
        let clips = [clip(0, 2), clip(3, 0)];
        let place = Place::new([0.0; 3], 0.0, 1.0);
        let mut mover = Mover::new(0, place, Step { clip: 0, time: 1.5 });
        let mut own = Vec::new();
        assert_eq!(mixed(&clips, &poses, &mut own, &mover, 9), Some(IS_OWN));
        mover.before = Some((Step { clip: 1, time: 0.0 }, 0.5));
        assert_eq!(mixed(&clips, &poses, &mut own, &mover, 9), Some(IS_OWN + 1));
        assert_eq!(own.iter().map(|a| a.point([0.0; 3])[0]).collect::<Vec<_>>(), [1.5, 5.75]);
        // What stands still needs no other
        mover = Mover::new(0, place, Step { clip: 1, time: 1.0 });
        assert_eq!(mixed(&clips, &poses, &mut own, &mover, 9), None);
        // Unless it leans over
        mover.lean = [0.0, 0.1];
        assert_eq!(mixed(&clips, &poses, &mut own, &mover, 9), Some(IS_OWN + 2));
    }

    #[test]
    fn trees_fall_where_they_lean() {
        let near = |a: Vec3, b: Vec3| assert!(sub(a, b).iter().all(|d| d.abs() < 1e-5), "{a:?} {b:?}");
        let quarter = std::f32::consts::FRAC_PI_2;
        near(leaning([0.0; 2]).point([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        near(leaning([quarter, 0.0]).point([0.0, 2.0, 0.0]), [2.0, 0.0, 0.0]);
        near(leaning([0.0, quarter]).point([0.0, 2.0, 0.0]), [0.0, 0.0, 2.0]);
        // What lies in the axis stays
        near(leaning([0.0, quarter]).point([3.0, 0.0, 0.0]), [3.0, 0.0, 0.0]);
    }
}
