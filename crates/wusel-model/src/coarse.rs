// SPDX-License-Identifier: GPL-3.0-or-later

//! The same shape with fewer triangles, for where it is small in the picture.
//!
//! Corner after corner is drawn into a neighbour, first where that changes the shape least: each
//! corner remembers the planes of the triangles that met there, and moving it costs the squares of
//! its distances to them. (Garland and Heckbert, Surface Simplification Using Quadric Error Metrics,
//! 1997.) What is painted there counts in the same way: a cheek is flat, but the eye on it stays where
//! it is. Corners that stay keep their places, so pictures and bones fit as before.
//!
//! What is a small body of its own costs hardly anything to give up, but one sees that it is gone: the
//! eyes in a face. So each piece keeps a few triangles, unless it all consists of many little ones, and
//! what is around a very small one changes later than the rest, or the face would close over the eyes.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

use crate::{Mesh, Part};

type Place = [f64; 3];

/// Where a corner is in space, and on the picture as large as that is around the thing.
type Spot = [f64; 5];

/// So many triangles of a piece stay: those of a dot that is round from everywhere.
const DOT: usize = 8;

/// A piece is very small when its radius is at most this part of the whole's.
const SMALL: f64 = 0.12;

/// What is around it, up to so many times its radius, counts so much more.
const AROUND: (f64, f64) = (2.5, 100.0);

/// A picture that slips on the surface is so much worse than a surface that is elsewhere.
const PAINT: f64 = 2.0;

fn sub(a: Place, b: Place) -> Place {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Place, b: Place) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Place, b: Place) -> Place {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn along(a: &Spot, b: &Spot) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// Sum of squares of distances to planes, in space and on the picture at once (Garland and Heckbert,
/// Simplifying Surfaces with Color and Texture using Quadric Error Metrics, 1998).
#[derive(Clone, Copy, Default)]
struct Planes {
    twice: [[f64; 5]; 5],
    once: Spot,
    rest: f64,
}

impl Planes {
    /// The plane of a triangle, times `weight`.
    fn of([a, b, c]: [&Spot; 3], weight: f64) -> Planes {
        let less = |a: &Spot, b: &Spot| -> Spot { std::array::from_fn(|i| a[i] - b[i]) };
        let long = |a: Spot| {
            let long = along(&a, &a).sqrt();
            if long > 0.0 { a.map(|x| x / long) } else { a }
        };
        let one = long(less(b, a));
        let way = less(c, a);
        let part = along(&way, &one);
        let two = long(std::array::from_fn(|i| way[i] - part * one[i]));
        let (on_one, on_two) = (along(a, &one), along(a, &two));
        let same = |i, j| if i == j { 1.0 } else { 0.0 };
        Planes {
            twice: std::array::from_fn(|i| {
                std::array::from_fn(|j| (same(i, j) - one[i] * one[j] - two[i] * two[j]) * weight)
            }),
            once: std::array::from_fn(|i| (on_one * one[i] + on_two * two[i] - a[i]) * weight),
            rest: (along(a, a) - on_one * on_one - on_two * on_two) * weight,
        }
    }

    /// The plane in space through a place, times `weight`; `up` is one long.
    fn across([x, y, z]: Place, through: Place, weight: f64) -> Planes {
        let (up, far) = ([x, y, z, 0.0, 0.0], dot([x, y, z], through));
        Planes {
            twice: up.map(|a| up.map(|b| a * b * weight)),
            once: up.map(|a| -far * a * weight),
            rest: far * far * weight,
        }
    }

    fn add(&mut self, other: &Planes) {
        for (a, b) in self.twice.iter_mut().flatten().zip(other.twice.iter().flatten()) {
            *a += b;
        }
        self.once.iter_mut().zip(other.once).for_each(|(a, b)| *a += b);
        self.rest += other.rest;
    }

    fn times(&mut self, much: f64) {
        self.twice.iter_mut().flatten().chain(&mut self.once).for_each(|x| *x *= much);
        self.rest *= much;
    }

    fn at(&self, spot: &Spot) -> f64 {
        let twice: f64 = self.twice.iter().zip(spot).map(|(row, x)| along(row, spot) * x).sum();
        (twice + 2.0 * along(&self.once, spot) + self.rest).max(0.0)
    }
}

/// To draw one corner into another.
struct Step {
    cost: f64,
    from: u32,
    to: u32,
    /// How often both had changed when that was found out
    changes: [u32; 2],
}

impl Ord for Step {
    fn cmp(&self, other: &Step) -> Ordering {
        // (the cheapest first; then always the same)
        other.cost.total_cmp(&self.cost).then((other.from, other.to).cmp(&(self.from, self.to)))
    }
}

impl PartialOrd for Step {
    fn partial_cmp(&self, other: &Step) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Step {
    fn eq(&self, other: &Step) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Step {}

/// Room for what [`Work::heirs`] finds: it is asked very often.
#[derive(Default)]
struct Heirs {
    /// Who, and by whom
    heirs: Vec<(u32, u32)>,
    others: Vec<u32>,
}

struct Work<'a> {
    mesh: &'a Mesh,
    /// Several of the mesh's corners may be at one place: with other directions, or elsewhere on the picture
    spots: Vec<u32>,
    places: Vec<Place>,
    /// For each of the mesh's corners
    whole: Vec<Spot>,
    planes: Vec<Planes>,
    /// How much what changes at each place counts
    counts: Vec<f64>,
    changes: Vec<u32>,
    /// The triangles at each place, and all of them; gone ones have the same place twice
    at: Vec<Vec<u32>>,
    triangles: Vec<[u32; 3]>,
    /// The piece each place is part of: what hangs together
    pieces: Vec<u32>,
}

impl Work<'_> {
    fn there(&self, triangle: u32) -> [u32; 3] {
        self.triangles[triangle as usize].map(|v| self.spots[v as usize])
    }

    fn is_there(&self, triangle: u32) -> bool {
        let [a, b, c] = self.there(triangle);
        a != b && b != c && c != a
    }

    /// Which corner at `to` takes the place of each at `from`: that at the other end of an edge of both.
    /// Others get the nearest on the picture; how many those are comes second.
    fn heirs(&self, from: u32, to: u32, Heirs { heirs, others }: &mut Heirs) -> usize {
        heirs.clear();
        others.clear();
        for &t in &self.at[from as usize] {
            let corners = self.triangles[t as usize];
            let one = |spot| corners.into_iter().find(|v| self.spots[*v as usize] == spot);
            let Some(own) = one(from) else { continue };
            match one(to) {
                Some(heir) if heirs.iter().all(|h| h.0 != own) => heirs.push((own, heir)),
                Some(_) => {}
                None => others.push(own),
            }
        }
        others.sort_unstable();
        others.dedup();
        others.retain(|own| heirs.iter().all(|h| h.0 != *own));
        let on = |v: u32| self.mesh.vertices[v as usize].uv;
        for &own in &*others {
            let far = |v: &u32| (on(*v)[0] - on(own)[0]).hypot(on(*v)[1] - on(own)[1]);
            let there = self.at[to as usize].iter().flat_map(|t| self.triangles[*t as usize]);
            let there = there.filter(|v| self.spots[*v as usize] == to);
            if let Some(heir) = there.min_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b))) {
                heirs.push((own, heir));
            }
        }
        others.len()
    }

    fn step(&self, from: u32, to: u32, room: &mut Heirs) -> Step {
        let way = sub(self.places[to as usize], self.places[from as usize]);
        let long = dot(way, way);
        let torn = self.heirs(from, to, room);
        let heirs = &room.heirs;
        // Pictures shall not tear, and what hangs on one bone shall not hang on another
        let bones = heirs.first().map_or(0.0, |&(a, b)| self.apart(a, b));
        let counts = self.counts[from as usize].max(self.counts[to as usize]);
        let other = long * long * (0.001 + 40.0 * torn as f64 + 0.1 * bones) * counts;
        let moved = |&(own, heir): &(u32, u32)| {
            let there = &self.whole[heir as usize];
            self.planes[own as usize].at(there) + self.planes[heir as usize].at(there)
        };
        let cost = heirs.iter().map(moved).sum::<f64>() + other;
        Step { cost, from, to, changes: [self.changes[from as usize], self.changes[to as usize]] }
    }

    /// From 0 to 1: how differently two corners hang on bones.
    fn apart(&self, a: u32, b: u32) -> f64 {
        let Some((a, b)) = self.mesh.skin.get(a as usize).zip(self.mesh.skin.get(b as usize)) else { return 0.0 };
        let same = |(bone, part): (&u8, &u8)| {
            let other = b.bones.iter().zip(&b.parts).filter(|o| o.0 == bone).map(|o| u32::from(*o.1)).sum::<u32>();
            other.min(u32::from(*part))
        };
        1.0 - f64::from(a.bones.iter().zip(&a.parts).map(same).sum::<u32>().min(255)) / 255.0
    }

    /// Would a triangle look to the other side?
    fn flips(&self, from: u32, to: u32) -> bool {
        self.at[from as usize].iter().filter(|t| self.is_there(**t)).any(|&t| {
            let spots = self.there(t);
            if spots.contains(&to) {
                return false;
            }
            let up = |spots: [u32; 3]| {
                let [a, b, c] = spots.map(|s| self.places[s as usize]);
                cross(sub(b, a), sub(c, a))
            };
            let (before, after) = (up(spots), up(spots.map(|s| if s == from { to } else { s })));
            dot(before, after) <= 0.1 * (dot(before, before) * dot(after, after)).sqrt()
        })
    }

    /// Middle and radius of the very small pieces.
    fn dots(&self) -> Vec<(Place, f64)> {
        let mut boxes: BTreeMap<u32, [Place; 2]> = BTreeMap::new();
        let mut whole = [[f64::MAX; 3], [f64::MIN; 3]];
        for (spot, place) in self.places.iter().enumerate().filter(|(spot, _)| !self.at[*spot].is_empty()) {
            let own = boxes.entry(self.pieces[spot]).or_insert([[f64::MAX; 3], [f64::MIN; 3]]);
            for [low, high] in [own, &mut whole] {
                for i in 0..3 {
                    low[i] = low[i].min(place[i]);
                    high[i] = high[i].max(place[i]);
                }
            }
        }
        let radius = |[low, high]: &[Place; 2]| (0..3).map(|i| high[i] - low[i]).fold(0.0, f64::max) / 2.0;
        let most = SMALL * radius(&whole);
        let small = boxes.values().filter(|b| radius(b) <= most);
        small.map(|b| ([0, 1, 2].map(|i| (b[0][i] + b[1][i]) / 2.0), radius(b))).collect()
    }

    fn neighbours(&self, of: u32) -> Vec<u32> {
        let there = self.at[of as usize].iter().filter(|t| self.is_there(**t));
        let mut all: Vec<u32> = there.flat_map(|t| self.there(*t)).filter(|s| *s != of).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
}

/// A number for each place, the same for all that hang together.
fn pieces(places: usize, triangles: impl Iterator<Item = [u32; 3]>) -> Vec<u32> {
    fn first(of: &mut [u32], mut i: u32) -> u32 {
        while of[i as usize] != i {
            of[i as usize] = of[of[i as usize] as usize];
            i = of[i as usize];
        }
        i
    }
    let mut of: Vec<u32> = (0..places as u32).collect();
    for [a, b, c] in triangles {
        for other in [b, c] {
            let (one, two) = (first(&mut of, a), first(&mut of, other));
            of[one.max(two) as usize] = one.min(two);
        }
    }
    (0..places as u32).map(|i| first(&mut of, i)).collect()
}

/// Where each corner is, also on the picture: that is as large there as each part is in space.
fn whole(mesh: &Mesh) -> Vec<Spot> {
    let mut large = vec![0.0; mesh.vertices.len()];
    for part in &mesh.parts {
        let corners = &mesh.indices[part.indices.start as usize..part.indices.end as usize];
        let areas = corners.chunks_exact(3).map(|t| {
            let [a, b, c] = [0, 1, 2].map(|i| &mesh.vertices[t[i] as usize]);
            let ways = [b, c].map(|to| sub(to.place.map(f64::from), a.place.map(f64::from)));
            let on = [b, c].map(|to| [0, 1].map(|i| f64::from(to.uv[i] - a.uv[i])));
            let up = cross(ways[0], ways[1]);
            (dot(up, up).sqrt(), (on[0][0] * on[1][1] - on[0][1] * on[1][0]).abs())
        });
        let (space, picture) = areas.fold((0.0, 0.0), |sum, one| (sum.0 + one.0, sum.1 + one.1));
        if picture > 0.0 {
            corners.iter().for_each(|v| large[*v as usize] = PAINT * (space / picture).sqrt());
        }
    }
    let spot = |(v, large): (&crate::Vertex, f64)| {
        let ([x, y, z], [u, v]) = (v.place.map(f64::from), v.uv.map(|x| f64::from(x) * large));
        [x, y, z, u, v]
    };
    mesh.vertices.iter().zip(large).map(spot).collect()
}

/// The mesh with at most so many triangles, if that can be done; each part keeps its material.
pub fn coarser(mesh: &Mesh, most: usize) -> Mesh {
    let mut known = HashMap::new();
    let mut places = Vec::new();
    let spots = mesh.vertices.iter().map(|v| {
        *known.entry(v.place.map(|x| (x + 0.0).to_bits())).or_insert_with(|| {
            places.push(v.place.map(f64::from));
            places.len() as u32 - 1
        })
    });
    let spots: Vec<u32> = spots.collect();
    let triangles: Vec<[u32; 3]> = mesh.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    let mut work = Work {
        mesh,
        whole: whole(mesh),
        planes: vec![Planes::default(); mesh.vertices.len()],
        counts: vec![1.0; places.len()],
        changes: vec![0; places.len()],
        at: vec![Vec::new(); places.len()],
        pieces: pieces(places.len(), triangles.iter().map(|t| t.map(|v| spots[v as usize]))),
        spots,
        places,
        triangles,
    };
    let mut edges: HashMap<[u32; 2], (u32, u32)> = HashMap::new();
    let mut left = 0;
    // (how many triangles each piece has, and how many of them have to stay)
    let mut has = vec![0usize; work.places.len()];
    for t in (0..work.triangles.len() as u32).filter(|&t| work.is_there(t)).collect::<Vec<_>>() {
        left += 1;
        let spots = work.there(t);
        has[work.pieces[spots[0] as usize] as usize] += 1;
        let [a, b, c] = spots.map(|s| work.places[s as usize]);
        let up = cross(sub(b, a), sub(c, a));
        let long = dot(up, up).sqrt();
        for (i, spot) in spots.into_iter().enumerate() {
            work.at[spot as usize].push(t);
            if long > 0.0 {
                let corners = work.triangles[t as usize];
                let planes = Planes::of(corners.map(|v| &work.whole[v as usize]), long / 2.0);
                work.planes[corners[i] as usize].add(&planes);
            }
            let next = spots[(i + 1) % 3];
            edges.entry([spot.min(next), spot.max(next)]).or_insert((0, t)).0 += 1;
        }
    }
    // Where the surface ends it shall end there afterwards, too
    let mut ends: Vec<_> = edges.iter().filter(|(_, (many, _))| *many == 1).map(|(e, (_, t))| (*e, *t)).collect();
    ends.sort_unstable();
    for ([from, to], t) in ends {
        let [a, b, c] = work.there(t).map(|s| work.places[s as usize]);
        let along = sub(work.places[to as usize], work.places[from as usize]);
        let side = cross(along, cross(sub(b, a), sub(c, a)));
        let long = dot(side, side).sqrt();
        if long > 0.0 {
            let planes = Planes::across(side.map(|x| x / long), work.places[from as usize], dot(along, along));
            for v in work.triangles[t as usize].into_iter().filter(|v| [from, to].contains(&work.spots[*v as usize])) {
                work.planes[v as usize].add(&planes);
            }
        }
    }
    let few = if has.iter().map(|n| DOT.min(*n)).sum::<usize>() * 2 <= most { DOT } else { 0 };
    if few > 0 {
        let dots = work.dots();
        for (place, counts) in work.places.iter().zip(&mut work.counts) {
            let near = |(middle, radius): &(Place, f64)| {
                let way = sub(*place, *middle);
                dot(way, way) <= (AROUND.0 * radius).powi(2)
            };
            if dots.iter().any(near) {
                *counts = AROUND.1;
            }
        }
        for (planes, spot) in work.planes.iter_mut().zip(&work.spots) {
            planes.times(work.counts[*spot as usize]);
        }
    }
    let room = &mut Heirs::default();
    let mut steps: BinaryHeap<Step> = edges.keys().flat_map(|&[a, b]| [work.step(a, b, room), work.step(b, a, room)]).collect();
    while left > most {
        let Some(Step { from, to, changes, .. }) = steps.pop() else { break };
        if changes != [work.changes[from as usize], work.changes[to as usize]] || work.flips(from, to) {
            continue;
        }
        let piece = work.pieces[from as usize] as usize;
        let between = |t: &&u32| work.is_there(**t) && work.there(**t).contains(&to);
        if has[piece] < few + work.at[from as usize].iter().filter(between).count() {
            continue;
        }
        work.heirs(from, to, room);
        let heirs = &room.heirs;
        for &(own, heir) in heirs {
            let planes = work.planes[own as usize];
            work.planes[heir as usize].add(&planes);
        }
        for t in std::mem::take(&mut work.at[from as usize]) {
            let was = work.is_there(t);
            for corner in &mut work.triangles[t as usize] {
                if let Some((_, heir)) = heirs.iter().find(|h| h.0 == *corner) {
                    *corner = *heir;
                }
            }
            if work.is_there(t) {
                work.at[to as usize].push(t);
            } else if was {
                left -= 1;
                has[piece] -= 1;
            }
        }
        let gone: Vec<u32> = work.at[to as usize].iter().copied().filter(|t| work.is_there(*t)).collect();
        work.at[to as usize] = gone;
        work.changes[from as usize] += 1;
        work.changes[to as usize] += 1;
        for next in work.neighbours(to) {
            steps.push(work.step(next, to, room));
            steps.push(work.step(to, next, room));
        }
    }
    // Only the corners that are still used
    let mut out = Mesh { name: mesh.name.clone(), ..Mesh::default() };
    let mut numbers = HashMap::new();
    for part in &mesh.parts {
        let from = out.indices.len() as u32;
        for t in (part.indices.start / 3..part.indices.end / 3).filter(|&t| work.is_there(t)) {
            for v in work.triangles[t as usize] {
                let number = *numbers.entry(v).or_insert_with(|| {
                    out.vertices.push(mesh.vertices[v as usize]);
                    out.skin.extend(mesh.skin.get(v as usize));
                    out.vertices.len() as u32 - 1
                });
                out.indices.push(number);
            }
        }
        if out.indices.len() as u32 > from {
            out.parts.push(Part { indices: from..out.indices.len() as u32, material: part.material });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Hold, Vertex};

    /// A sheet of so many squares each way, bent by `at`.
    fn sheet(many: u32, at: impl Fn(f32, f32) -> [f32; 3]) -> Mesh {
        let row = many + 1;
        let corner = |i: u32| {
            let uv = [(i % row) as f32 / many as f32, (i / row) as f32 / many as f32];
            Vertex { place: at(uv[0], uv[1]), uv, ..Vertex::default() }
        };
        let square = |i: u32| {
            let a = i / many * row + i % many;
            [a, a + row, a + 1, a + 1, a + row, a + row + 1]
        };
        let indices: Vec<u32> = (0..many * many).flat_map(square).collect();
        Mesh {
            vertices: (0..row * row).map(corner).collect(),
            parts: vec![Part { indices: 0..indices.len() as u32, material: 0 }],
            indices,
            ..Mesh::default()
        }
    }

    fn area(mesh: &Mesh) -> f64 {
        let up = |t: &[u32]| {
            let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[t[i] as usize].place.map(f64::from));
            let up = cross(sub(b, a), sub(c, a));
            dot(up, up).sqrt() / 2.0
        };
        mesh.indices.chunks_exact(3).map(up).sum()
    }

    #[test]
    fn what_is_flat_needs_only_two() {
        let mesh = sheet(8, |u, v| [u, 0.0, v]);
        let few = coarser(&mesh, 2);
        assert_eq!((few.indices.len(), few.vertices.len()), (6, 4));
        assert!((area(&few) - 1.0).abs() < 1e-6);
        assert!(few.vertices.iter().all(|v| v.uv == [v.place[0], v.place[2]]));
    }

    #[test]
    fn a_tube_stays_round_and_whole() {
        // Its picture ends where it begins again: two corners at each place there
        let tube = |u: f32, v: f32| {
            let turn = if u == 1.0 { 0.0 } else { u * std::f32::consts::TAU };
            [turn.cos(), v * 3.0, turn.sin()]
        };
        let mut mesh = sheet(24, tube);
        mesh.skin = vec![Hold::default(); mesh.vertices.len()];
        let few = coarser(&mesh, 60);
        assert!(few.indices.len() <= 180 && few.skin.len() == few.vertices.len());
        assert!((area(&few) / area(&mesh) - 1.0).abs() < 0.05, "{} {}", area(&few), area(&mesh));
        // No triangle goes from one end of the picture to the other
        assert!(few.indices.chunks_exact(3).all(|t| {
            let u = [0, 1, 2].map(|i| few.vertices[t[i] as usize].uv[0]);
            u.iter().fold(0.0f32, |a, b| a.max(*b)) - u.iter().fold(1.0f32, |a, b| a.min(*b)) < 0.6
        }));
    }

    #[test]
    fn what_is_painted_stays_in_place() {
        // A flat cheek with an eye on it: there the picture is drawn wider
        let on = |x: f32, z: f32| {
            let much = 0.12 * (-((x - 0.4).powi(2) + (z - 0.6).powi(2)) / 0.02).exp();
            [x + much, z - much]
        };
        let mut mesh = sheet(24, |u, v| [u, 0.0, v]);
        mesh.vertices.iter_mut().for_each(|v| v.uv = on(v.place[0], v.place[2]));
        let few = coarser(&mesh, 120);
        assert!(few.indices.len() <= 360);
        let mut worst = 0.0f32;
        for i in 0..400 {
            let (x, z) = ((i % 20) as f32 / 20.0 + 0.025, (i / 20) as f32 / 20.0 + 0.025);
            let there = few.indices.chunks_exact(3).find_map(|t| {
                let [a, b, c] = [0, 1, 2].map(|i| few.vertices[t[i] as usize]);
                let side = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0]);
                let parts = [side(b.place, c.place), side(c.place, a.place), side(a.place, b.place)];
                let all: f32 = parts.iter().sum();
                let inside = all != 0.0 && parts.iter().all(|p| p / all >= -1e-4);
                inside.then(|| [0, 1].map(|i| (parts[0] * a.uv[i] + parts[1] * b.uv[i] + parts[2] * c.uv[i]) / all))
            });
            let (there, right) = (there.expect("no hole in it"), on(x, z));
            worst = worst.max((there[0] - right[0]).hypot(there[1] - right[1]));
        }
        assert!(worst < 0.03, "{worst}");
    }

    /// Balls next to each other, each with its middle at x and so wide to each side.
    fn balls(all: &[(f32, f32)]) -> Mesh {
        let mut mesh = Mesh::default();
        for &(x, wide) in all {
            let ball = |u: f32, v: f32| {
                let (turn, up) = (if u == 1.0 { 0.0 } else { u * std::f32::consts::TAU }, v * std::f32::consts::PI);
                // (at its ends all corners are one)
                let round = if v == 0.0 || v == 1.0 { 0.0 } else { up.sin() };
                [x + wide * round * turn.cos(), wide * up.cos(), wide * round * turn.sin()]
            };
            let (one, first) = (sheet(8, ball), mesh.vertices.len() as u32);
            mesh.vertices.extend(one.vertices);
            mesh.indices.extend(one.indices.iter().map(|i| i + first));
        }
        mesh.parts = vec![Part { indices: 0..mesh.indices.len() as u32, material: 0 }];
        mesh
    }

    #[test]
    fn eyes_stay_in_a_face() {
        let own = |mesh: &Mesh, from: f32| {
            let there = |t: &&[u32]| t.iter().all(|v| mesh.vertices[*v as usize].place[0] > from);
            let places = mesh.indices.chunks_exact(3).filter(there).flatten().map(|v| mesh.vertices[*v as usize].place);
            let ends = places.clone().fold([f32::MAX, f32::MIN], |[a, b], p| [a.min(p[1]), b.max(p[1])]);
            (places.count() / 3, ends[1] - ends[0])
        };
        let mut mesh = balls(&[(0.0, 1.0), (3.0, 0.1), (4.0, 0.1)]);
        while mesh.indices.len() / 3 > 48 {
            mesh = coarser(&mesh, (mesh.indices.len() / 6).max(48));
            let (both, high) = own(&mesh, 2.0);
            assert!(both >= 2 * DOT && high > 0.12, "{both} {high}");
        }
        // Where there are only little things, each may go
        let many: Vec<_> = (0..40).map(|i| (i as f32, 0.1)).collect();
        assert!(coarser(&balls(&many), 100).indices.len() <= 300);
    }
}
