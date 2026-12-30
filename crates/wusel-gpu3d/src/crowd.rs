// SPDX-License-Identifier: GPL-3.0-or-later

//! Many things that stand still: woods, rocks, houses. Only those in view are drawn, and the smaller
//! one is in the picture, the simpler.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use wusel_gpu::gpu::Gpu;

use crate::draw::{Place, Renderer, Thing};
use crate::load::Loaded;
use crate::math::{Matrix, dot, sub};
use crate::shade::{LAYERS, Suns};
use crate::span::Span;
use crate::stamps::{Stamps, Stood};
use crate::{Vec3, View, land};
use wusel_land::Shape;

/// Side of a square of the world whose things are looked at together, in units.
const SQUARE: f32 = 32.0;
/// In the pictures of the sun a thing may be so much coarser: only its outline is seen there.
const COARSER: f32 = 3.0;
/// And so much larger a picture of it.
const LARGER: f32 = 2.0;

/// One look of a thing.
#[derive(Clone, Copy, Debug)]
pub struct Level {
    /// Which mesh of the model shows its leaves, and which one what has no holes: trunks are mostly
    /// hidden and may be coarser
    pub leaves: usize,
    pub solid: usize,
    /// It is good enough while the thing's radius has at most so many pixels
    pub most: f32,
    /// 0: seen from close by; 1: leaves are lit as a whole; 2: everything is
    pub away: u8,
}

/// A kind of thing.
pub struct Kind {
    pub model: usize,
    /// From fine to coarse
    pub levels: Vec<Level>,
    /// The mesh that is to be seen in its picture: its finest look, together with what else belongs
    /// to it and is drawn by somebody else ([`crate::Figure::part`])
    pub painted: usize,
    /// How far anything of it is from its place at most
    pub radius: f32,
    /// With fewer pixels than this for its radius it is not drawn at all
    pub least: f32,
    /// While the radius of a ball around it has at most so many pixels, it is only a picture
    /// instead; 0: never. A kind gets that picture when it is wanted for the first time ([`Crowd::press`])
    pub stamps: f32,
}

struct Square {
    /// Kind and place; first what is seen from the farthest
    things: Vec<(u32, Place)>,
    ball: (Vec3, f32),
}

/// Which square a place is on.
fn on([x, z]: [f32; 2]) -> [i32; 2] {
    [x, z].map(|a| (a / SQUARE).floor() as i32)
}

impl Square {
    fn new(things: Vec<(u32, Place)>, kinds: &[Kind]) -> Square {
        let mut new = Square { things, ball: ([0.0; 3], 0.0) };
        new.changed(kinds);
        new
    }

    /// Other things are here, or elsewhere, than before.
    fn changed(&mut self, kinds: &[Kind]) {
        // How far away it may be, in pixels that are as large as the world
        let seen = |(kind, place): &(u32, Place)| {
            let of = &kinds[*kind as usize];
            of.radius * place.size / of.least
        };
        self.things.sort_by(|a, b| seen(b).total_cmp(&seen(a)));
        let ends = [0, 1, 2].map(|i| {
            let along = || self.things.iter().map(|(_, p)| p.at[i]);
            (along().fold(f32::MAX, f32::min), along().fold(f32::MIN, f32::max))
        });
        let middle = ends.map(|(low, high)| (low + high) / 2.0);
        let away = |(kind, place): &(u32, Place)| {
            let to = sub(place.at, middle);
            dot(to, to).sqrt() + kinds[*kind as usize].radius * place.size
        };
        self.ball = (middle, self.things.iter().map(away).fold(0.0, f32::max));
    }
}

/// Places for each kind and level, one after the other.
#[derive(Default)]
struct Lists(Vec<Vec<Place>>);

/// What the lists depend on, but for what stands there.
struct Looked {
    view: View,
    far: f32,
    high: f32,
    /// For each picture of the sun: was it to be painted?
    suns: [(bool, Matrix); LAYERS],
}

impl Looked {
    /// Would they be the same now? (What throws shadows into a picture that isn't painted does no harm.)
    fn holds(&self, view: &View, suns: &Suns, far: f32, high: f32) -> bool {
        let lit = suns.all.iter().zip(&self.suns).all(|(sun, (new, matrix))| !sun.new || *new && sun.matrix == *matrix);
        lit && self.view == *view && [self.far, self.high] == [far, high]
    }
}

pub struct Crowd {
    models: Vec<Arc<Loaded>>,
    kinds: Vec<Kind>,
    /// For each kind the number of its first level among those of all
    first: Vec<usize>,
    squares: BTreeMap<[i32; 2], Square>,
    /// What is in the picture, and in each one of the sun
    lists: [Lists; 1 + LAYERS],
    /// All of them together, and where in there each level of a kind is
    places: Vec<Place>,
    ranges: [Vec<(usize, Level, Range<u32>)>; 1 + LAYERS],
    stamps: Stamps,
    /// For each kind the number of its picture among those
    pressed: Vec<Option<u32>>,
    /// And whether it has none yet, but would have been seen as one
    wanted: Vec<bool>,
    /// For each kind where a picture of it stands; again in the picture and in each one of the sun
    stamped: [Lists; 1 + LAYERS],
    stood: [Vec<Stood>; 1 + LAYERS],
    /// So many times larger than it is a thing counts as when it may become a picture of itself
    flat: f32,
    /// Has anything come or gone since somebody asked?
    new: bool,
    /// What the lists were made for; none if something is different there since
    looked: Option<Looked>,
}

impl Crowd {
    pub fn new(gpu: &Gpu, renderer: &Renderer, models: Vec<Arc<Loaded>>, mut kinds: Vec<Kind>, things: Vec<(usize, Place)>) -> Crowd {
        kinds.iter_mut().filter(|k| models[k.model].is_owned()).for_each(|k| k.stamps = 0.0);
        // (from here on for the radius from its place, as everything else)
        kinds.iter_mut().for_each(|k| k.stamps *= k.radius / models[k.model].ball(k.painted).1);
        let mut squares: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (kind, place) in things {
            squares.entry(on([place.at[0], place.at[2]])).or_default().push((kind as u32, place));
        }
        let mut all = 0;
        let first = kinds.iter().map(|k| {
            all += k.levels.len();
            all - k.levels.len()
        });
        let first = first.collect();
        let mut crowd = Crowd {
            lists: std::array::from_fn(|_| Lists(vec![Vec::new(); all])),
            first,
            squares: squares.into_iter().map(|(key, things)| (key, Square::new(things, &kinds))).collect(),
            models,
            places: Vec::new(),
            ranges: Default::default(),
            stamps: Stamps::new(renderer),
            pressed: vec![None; kinds.len()],
            wanted: vec![false; kinds.len()],
            stamped: std::array::from_fn(|_| Lists(vec![Vec::new(); kinds.len()])),
            stood: Default::default(),
            kinds,
            flat: renderer.care.coarse / renderer.care.flat,
            new: true,
            looked: None,
        };
        crowd.press_all(gpu, renderer);
        crowd
    }

    /// From now on it is drawn by this one.
    pub(crate) fn follow(&mut self, renderer: &Renderer) {
        self.looked = None;
        self.flat = renderer.care.coarse / renderer.care.flat;
    }

    /// Makes the pictures of everything that stands there, so that nobody has to wait for them later.
    pub fn press_all(&mut self, gpu: &Gpu, renderer: &Renderer) {
        for (kind, _) in self.squares.values().flat_map(|s| &s.things) {
            let kind = *kind as usize;
            self.wanted[kind] = self.kinds[kind].stamps > 0.0 && self.pressed[kind].is_none();
        }
        self.press(gpu, renderer, usize::MAX);
    }

    /// Makes the pictures of `most` of the kinds that would have been one in what was looked at last.
    pub fn press(&mut self, gpu: &Gpu, renderer: &Renderer, most: usize) {
        let kinds: Vec<_> = (0..).zip(&mut self.wanted).filter(|(_, wanted)| **wanted).take(most).collect();
        let kinds: Vec<usize> = kinds.into_iter().map(|(kind, wanted)| (*wanted = false, kind).1).collect();
        let finest = |kind: &usize| {
            let Kind { model, painted, .. } = self.kinds[*kind];
            (&*self.models[model], painted, self.models[model].ball(painted))
        };
        let of: Vec<_> = kinds.iter().map(finest).collect();
        if !of.is_empty() {
            self.looked = None;
        }
        for (kind, number) in kinds.iter().zip(renderer.stamp(gpu, &mut self.stamps, &of)) {
            self.pressed[*kind] = number;
        }
    }

    /// Has anything changed since this was asked last? Then it throws other shadows: [`Renderer::changed`].
    pub fn renewed(&mut self) -> bool {
        std::mem::take(&mut self.new)
    }

    /// Something is different.
    fn other(&mut self) {
        (self.new, self.looked) = (true, None);
    }

    /// One more is there.
    pub fn put(&mut self, kind: usize, place: Place) {
        let empty = || Square { things: Vec::new(), ball: ([0.0; 3], 0.0) };
        let square = self.squares.entry(on([place.at[0], place.at[2]])).or_insert_with(empty);
        square.things.push((kind as u32, place));
        square.changed(&self.kinds);
        self.other();
    }

    /// One of a kind isn't there any longer, which stood at `x` and `z`.
    pub fn take(&mut self, kind: usize, [x, z]: [f32; 2]) -> Option<Place> {
        let key = on([x, z]);
        let square = self.squares.get_mut(&key)?;
        // (on a heap the one that came last)
        let i = square.things.iter().rposition(|(k, p)| *k as usize == kind && [p.at[0], p.at[2]] == [x, z])?;
        let (_, place) = square.things.remove(i);
        if square.things.is_empty() {
            self.squares.remove(&key);
        } else {
            square.changed(&self.kinds);
        }
        self.other();
        Some(place)
    }

    /// `new` is there instead of `old`; what is in both stays.
    pub fn instead(&mut self, old: &[(usize, Place)], new: &[(usize, Place)]) {
        for (kind, place) in old.iter().filter(|o| !new.contains(o)) {
            self.gone(*kind, place);
        }
        for (kind, place) in new.iter().filter(|n| !old.contains(n)) {
            self.put(*kind, *place);
        }
    }

    /// As [`Crowd::take`], but exactly this one.
    fn gone(&mut self, kind: usize, place: &Place) {
        let key = on([place.at[0], place.at[2]]);
        let Some(square) = self.squares.get_mut(&key) else { return };
        let Some(i) = square.things.iter().position(|(k, p)| *k as usize == kind && p == place) else { return };
        square.things.remove(i);
        if square.things.is_empty() {
            self.squares.remove(&key);
        } else {
            square.changed(&self.kinds);
        }
        self.other();
    }

    /// Changes everything between two places: how high it is, how large, its tint. It stays where it is.
    pub fn each(&mut self, from: [f32; 2], to: [f32; 2], mut change: impl FnMut(usize, &mut Place)) {
        let ([west, north], [east, south]) = (on(from), on(to));
        for key in (west..=east).flat_map(|x| (north..=south).map(move |z| [x, z])) {
            let Some(square) = self.squares.get_mut(&key) else { continue };
            let there = |p: &Place| p.at[0] >= from[0] && p.at[0] <= to[0] && p.at[2] >= from[1] && p.at[2] <= to[1];
            let mut any = false;
            for (kind, place) in square.things.iter_mut().filter(|(_, p)| there(p)) {
                let [x, _, z] = place.at;
                change(*kind as usize, place);
                (place.at[0], place.at[2]) = (x, z);
                any = true;
            }
            if any {
                square.changed(&self.kinds);
                self.other();
            }
        }
    }

    /// Finds out what of it this view shows, at most `far` away, in a picture that is `high` pixels
    /// high, and what throws shadows into it.
    pub fn look(&mut self, shape: &Shape, view: &View, suns: &Suns, far: f32, high: f32) {
        if self.looked.as_ref().is_some_and(|l| l.holds(view, suns, far, high)) {
            return;
        }
        self.looked = Some(Looked { view: *view, far, high, suns: suns.all.map(|sun| (sun.new, sun.matrix)) });
        self.lists.iter_mut().chain(&mut self.stamped).flat_map(|l| &mut l.0).for_each(Vec::clear);
        let edges = view.edges();
        let pixel = view.pixel(high);
        let rounds = Span::new(self.squares.values().map(|s| s.ball)).rounds(shape, view, &suns.all, far);
        let (at, far) = view.reach(far);
        let mut near = Vec::new();
        for land::Round { moved: [x, z], .. } in rounds {
            for square in self.squares.values() {
                let (middle, radius) = square.ball;
                let middle = [middle[0] + x, middle[1], middle[2] + z];
                let (east, south, room) = (middle[0] - at[0], middle[2] - at[2], far + radius);
                if east * east + south * south > room * room {
                    continue;
                }
                let shades = suns.all.map(|sun| sun.new && sun.hits(middle, radius));
                let seen = edges.see(middle, radius);
                if seen || shades.contains(&true) {
                    near.push((view.away(middle), square, middle, [x, z], seen, shades));
                }
            }
        }
        // What is in front hides what is behind it: that comes later and is not painted at all
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (kinds, first, pressed, wanted) = (&self.kinds, &self.first, &self.pressed, &mut self.wanted);
        // As a picture if it is small enough in there, or in the look that its size needs
        let mut put = |(list, stamped): (&mut Lists, &mut Lists), (kind, place): (usize, Place), [small, pixels]: [f32; 2]| {
            let of = &kinds[kind];
            if small <= of.stamps && pressed[kind].is_some() {
                stamped.0[kind].push(place);
                return;
            }
            wanted[kind] |= small <= of.stamps;
            if let Some(level) = of.levels.iter().rposition(|l| pixels <= l.most) {
                list.0[first[kind] + level].push(place);
            }
        };
        let [pictured, of_suns @ ..] = &mut self.lists;
        let [stamped, of_suns_stamped @ ..] = &mut self.stamped;
        for (_, square, middle, [x, z], seen, shades) in near {
            let radius = square.ball.1;
            let moved = |place: &Place| Place { at: [place.at[0] + x, place.at[1], place.at[2] + z], ..*place };
            if seen {
                let all = edges.hold(middle, radius);
                // A pixel where the square is closest to the eye
                let finest = pixel * view.distance(middle, radius);
                for (kind, place) in &square.things {
                    let kind = *kind as usize;
                    let of = &kinds[kind];
                    let size = of.radius * place.size;
                    if size < of.least * finest {
                        break;
                    }
                    let place = moved(place);
                    let pixels = size / (pixel * view.distance(place.at, 0.0));
                    if pixels >= of.least && (all || edges.see(place.at, size)) {
                        put((pictured, stamped), (kind, place), [pixels * self.flat, pixels]);
                    }
                }
            }
            let of_suns = suns.all.iter().zip(of_suns.iter_mut().zip(&mut *of_suns_stamped));
            for ((i, (sun, (list, stamped))), _) in (0..).zip(of_suns).zip(shades).filter(|(_, shades)| *shades) {
                for (kind, place) in &square.things {
                    let kind = *kind as usize;
                    let size = kinds[kind].radius * place.size;
                    if size < kinds[kind].least * sun.pixel {
                        break;
                    }
                    let place = moved(place);
                    if sun.hits(place.at, size) {
                        // Its shadow is not finer than the picture either
                        // (but the coarse one stays while the viewer comes closer)
                        let dot = if i == 0 { sun.pixel.max(pixel * view.distance(place.at, 0.0)) } else { sun.pixel };
                        let pixels = size / dot;
                        put((list, stamped), (kind, place), [pixels / LARGER, pixels / COARSER]);
                    }
                }
            }
        }
        self.places.clear();
        for (list, ranges) in self.lists.iter().zip(&mut self.ranges) {
            ranges.clear();
            for (kind, of) in self.kinds.iter().enumerate() {
                for (i, level) in of.levels.iter().enumerate() {
                    let from = self.places.len() as u32;
                    self.places.extend_from_slice(&list.0[self.first[kind] + i]);
                    let to = self.places.len() as u32;
                    if to > from {
                        ranges.push((kind, *level, from..to));
                    }
                }
            }
        }
        for (stamped, stood) in self.stamped.iter().zip(&mut self.stood) {
            stood.clear();
            for (number, list) in self.pressed.iter().zip(&stamped.0).filter(|(_, list)| !list.is_empty()) {
                let from = self.places.len() as u32;
                self.places.extend_from_slice(list);
                stood.extend(number.map(|number| (number, from..self.places.len() as u32)));
            }
            // (those that share their textures one after the other)
            stood.sort_by_key(|(number, _)| *number);
        }
    }

    /// The pictures of what is far away, and where they stand: first those that are seen, then those
    /// in the pictures of the sun.
    pub fn stamps(&self) -> (&Stamps, &[Vec<Stood>; 1 + LAYERS]) {
        (&self.stamps, &self.stood)
    }

    /// Where everything stands that is in one of the pictures.
    pub fn places(&self) -> &[Place] {
        &self.places
    }

    fn things(&self, picture: usize) -> impl Iterator<Item = Thing<'_>> {
        self.ranges[picture].iter().flat_map(|(kind, level, places)| {
            self.models[self.kinds[*kind].model].look(*level, places.clone(), level.away)
        })
    }

    /// What is in the picture.
    pub fn seen(&self) -> Vec<Thing<'_>> {
        self.things(0).collect()
    }

    /// What is in the pictures of the sun.
    pub fn shading(&self) -> [Vec<Thing<'_>>; LAYERS] {
        std::array::from_fn(|i| self.things(1 + i).collect())
    }

    /// How many are in the last picture, their triangles, and how many more are only pictures; then
    /// the triangles in those of the sun.
    pub fn count(&self) -> [usize; 4] {
        let triangles = |i| self.things(i).map(|t| t.part.len() / 3 * t.places.len()).sum::<usize>();
        let many = self.ranges[0].iter().map(|(.., places)| places.len()).sum();
        let stamps = self.stood[0].iter().map(|(_, places)| places.len()).sum();
        [many, triangles(0), stamps, (1..=LAYERS).map(triangles).sum()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_holds_all_of_its_things() {
        let kind = |radius| Kind { model: 0, painted: 0, levels: Vec::new(), radius, least: 1.0, stamps: 0.0 };
        let kinds = [kind(1.0), kind(4.0)];
        let place = |x: f32, y: f32| Place::new([x, y, 3.0], 0.0, 1.0);
        let mut square = Square::new(vec![(0, place(1.0, 0.0)), (1, place(9.0, 0.0))], &kinds);
        assert_eq!(square.things[0].0, 1);
        assert_eq!(square.ball, ([5.0, 0.0, 3.0], 8.0));
        square.things.push((0, place(5.0, 20.0)));
        square.changed(&kinds);
        assert_eq!(square.ball.0, [5.0, 10.0, 3.0]);
        assert!(square.things.iter().all(|(k, p)| {
            let to = sub(p.at, square.ball.0);
            dot(to, to).sqrt() + kinds[*k as usize].radius <= square.ball.1 + 1e-4
        }));
        assert_eq!((on([-0.1, 32.0]), on([31.9, 64.0])), ([-1, 1], [0, 2]));
    }
}
