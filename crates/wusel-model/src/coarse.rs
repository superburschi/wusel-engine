// SPDX-License-Identifier: GPL-3.0-or-later

//! The same shape with fewer triangles, for where it is small in the picture.
//!
//! Corner after corner is drawn into a neighbour, first where that changes the shape least: each
//! corner remembers the planes of the triangles that met there, and moving it costs the squares of
//! its distances to them. (Garland and Heckbert, Surface Simplification Using Quadric Error Metrics,
//! 1997.) Corners that stay keep their numbers, so pictures and bones fit as before.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use crate::{Mesh, Part};

type Place = [f64; 3];

fn sub(a: Place, b: Place) -> Place {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Place, b: Place) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Place, b: Place) -> Place {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Sum of squares of distances to planes: for x², xy, xz, x, y², yz, y, z², z and 1.
#[derive(Clone, Copy, Default)]
struct Planes([f64; 10]);

impl Planes {
    /// The plane through a place, times `weight`; `up` is one long.
    fn new([a, b, c]: Place, through: Place, weight: f64) -> Planes {
        let d = -dot([a, b, c], through);
        Planes([a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].map(|x| x * weight))
    }

    fn add(&mut self, other: &Planes) {
        self.0.iter_mut().zip(other.0).for_each(|(a, b)| *a += b);
    }

    fn at(&self, [x, y, z]: Place) -> f64 {
        let q = &self.0;
        let twice = q[1] * x * y + q[2] * x * z + q[3] * x + q[5] * y * z + q[6] * y + q[8] * z;
        (q[0] * x * x + q[4] * y * y + q[7] * z * z + q[9] + 2.0 * twice).max(0.0)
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

struct Work<'a> {
    mesh: &'a Mesh,
    /// Several of the mesh's corners may be at one place: with other directions, or elsewhere on the picture
    spots: Vec<u32>,
    places: Vec<Place>,
    planes: Vec<Planes>,
    changes: Vec<u32>,
    /// The triangles at each place, and all of them; gone ones have the same place twice
    at: Vec<Vec<u32>>,
    triangles: Vec<[u32; 3]>,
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
    fn heirs(&self, from: u32, to: u32) -> (Vec<(u32, u32)>, usize) {
        let mut heirs: Vec<(u32, u32)> = Vec::new();
        let mut others = Vec::new();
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
        for &own in &others {
            let far = |v: &u32| (on(*v)[0] - on(own)[0]).hypot(on(*v)[1] - on(own)[1]);
            let there = self.at[to as usize].iter().flat_map(|t| self.triangles[*t as usize]);
            let there = there.filter(|v| self.spots[*v as usize] == to);
            if let Some(heir) = there.min_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b))) {
                heirs.push((own, heir));
            }
        }
        (heirs, others.len())
    }

    fn step(&self, from: u32, to: u32) -> Step {
        let mut planes = self.planes[from as usize];
        planes.add(&self.planes[to as usize]);
        let way = sub(self.places[to as usize], self.places[from as usize]);
        let long = dot(way, way);
        let (heirs, torn) = self.heirs(from, to);
        // Pictures shall not tear, and what hangs on one bone shall not hang on another
        let bones = heirs.first().map_or(0.0, |&(a, b)| self.apart(a, b));
        let cost = planes.at(self.places[to as usize]) + long * long * (0.001 + 4.0 * torn as f64 + 0.1 * bones);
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

    fn neighbours(&self, of: u32) -> Vec<u32> {
        let there = self.at[of as usize].iter().filter(|t| self.is_there(**t));
        let mut all: Vec<u32> = there.flat_map(|t| self.there(*t)).filter(|s| *s != of).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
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
        planes: vec![Planes::default(); places.len()],
        changes: vec![0; places.len()],
        at: vec![Vec::new(); places.len()],
        spots,
        places,
        triangles,
    };
    let mut edges: HashMap<[u32; 2], (u32, u32)> = HashMap::new();
    let mut left = 0;
    for t in (0..work.triangles.len() as u32).filter(|&t| work.is_there(t)).collect::<Vec<_>>() {
        left += 1;
        let spots = work.there(t);
        let [a, b, c] = spots.map(|s| work.places[s as usize]);
        let up = cross(sub(b, a), sub(c, a));
        let long = dot(up, up).sqrt();
        for (i, spot) in spots.into_iter().enumerate() {
            work.at[spot as usize].push(t);
            if long > 0.0 {
                work.planes[spot as usize].add(&Planes::new(up.map(|x| x / long), a, long / 2.0));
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
            let planes = Planes::new(side.map(|x| x / long), work.places[from as usize], dot(along, along));
            [from, to].iter().for_each(|s| work.planes[*s as usize].add(&planes));
        }
    }
    let mut steps: BinaryHeap<Step> = edges.keys().flat_map(|&[a, b]| [work.step(a, b), work.step(b, a)]).collect();
    while left > most {
        let Some(Step { from, to, changes, .. }) = steps.pop() else { break };
        if changes != [work.changes[from as usize], work.changes[to as usize]] || work.flips(from, to) {
            continue;
        }
        let (heirs, _) = work.heirs(from, to);
        let planes = work.planes[from as usize];
        work.planes[to as usize].add(&planes);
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
            }
        }
        let gone: Vec<u32> = work.at[to as usize].iter().copied().filter(|t| work.is_there(*t)).collect();
        work.at[to as usize] = gone;
        work.changes[from as usize] += 1;
        work.changes[to as usize] += 1;
        for next in work.neighbours(to) {
            steps.push(work.step(next, to));
            steps.push(work.step(to, next));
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
}
