// SPDX-License-Identifier: GPL-3.0-or-later

//! Leaves are pictures of whole twigs on cards, and most of such a card is hole: for each pixel of
//! that the renderer has to find out that nothing is there. So a card gets the outline of what is on it.

use std::collections::HashMap;

use crate::{Alpha, Model, Picture, Vertex};

/// Corners that an outline has at most, if that is possible: with more there are more triangles, but
/// hardly less holes.
const CORNERS: usize = 6;
/// The picture is looked at in so many pieces each way.
const PIECES: usize = 128;
/// A card stays as it is if more than this part of it would be left.
const WORTH: f32 = 0.85;

type Place = [f32; 2];

fn cross(o: Place, a: Place, b: Place) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

fn area(of: &[Place]) -> f32 {
    (1..of.len().max(2) - 1).map(|i| cross(of[0], of[i], of[i + 1])).sum::<f32>() / 2.0
}

/// The smallest polygon without dents around all of these, its area above 0.
fn around(mut places: Vec<Place>) -> Vec<Place> {
    places.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    places.dedup();
    let half = |places: &mut dyn Iterator<Item = Place>| {
        let mut out: Vec<Place> = Vec::new();
        for p in places {
            while let [.., a, b] = out[..]
                && cross(a, b, p) <= 0.0
            {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut out = half(&mut places.iter().copied());
    out.extend(half(&mut places.iter().rev().copied()));
    out
}

/// Takes away sides while there are more than `most` and makes their neighbours longer: always where the
/// polygon grows the least. It does not grow beyond the square from 0 to 1.
fn simpler(mut of: Vec<Place>, most: usize) -> Vec<Place> {
    while of.len() > most.max(3) {
        let n = of.len();
        let without = |i: usize| {
            let [a, b, c, d] = [0, 1, 2, 3].map(|k| of[(i + k) % n]);
            let (to, from) = ([b[0] - a[0], b[1] - a[1]], [c[0] - d[0], c[1] - d[1]]);
            let slant = to[0] * from[1] - to[1] * from[0];
            let t = ((d[0] - a[0]) * from[1] - (d[1] - a[1]) * from[0]) / slant;
            let corner = [a[0] + t * to[0], a[1] + t * to[1]];
            let good = slant.abs() > 1e-9 && t >= 1.0 && corner.iter().all(|x| (-1e-5..=1.00001).contains(x));
            good.then(|| (cross(b, corner, c).abs(), i, corner.map(|x| x.clamp(0.0, 1.0))))
        };
        let Some((_, i, corner)) = (0..n).filter_map(without).min_by(|a, b| a.0.total_cmp(&b.0)) else { break };
        of[(i + 1) % n] = corner;
        of.remove((i + 2) % n);
    }
    of
}

/// What of a polygon lies in a box.
fn within(mut of: Vec<Place>, low: Place, high: Place) -> Vec<Place> {
    for (axis, end, sign) in [(0, low[0], 1.0), (0, high[0], -1.0), (1, low[1], 1.0), (1, high[1], -1.0)] {
        let inside = |p: Place| (p[axis] - end) * sign;
        let mut left = Vec::new();
        for (i, &b) in of.iter().enumerate() {
            let a = of[(i + of.len() - 1) % of.len()];
            let (from, to) = (inside(a), inside(b));
            if (from > 0.0 && to < 0.0) || (from < 0.0 && to > 0.0) {
                // (from the same end for both boxes that meet here)
                let (a, b, from, to) = if from > 0.0 { (a, b, from, to) } else { (b, a, to, from) };
                let t = from / (from - to);
                let mut p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                p[axis] = end;
                left.push(p);
            }
            if to >= 0.0 {
                left.push(b);
            }
        }
        of = left;
    }
    of
}

/// The outline of what is in a box of the picture, both from 0 to 1.
fn outline(picture: &Picture, low: Place, high: Place, least: f32) -> Vec<Place> {
    let size = [picture.width, picture.height].map(|n| n as usize);
    let from = [0, 1].map(|i| (low[i] * size[i] as f32).floor() as usize);
    let to = [0, 1].map(|i| ((high[i] * size[i] as f32).ceil() as usize).min(size[i]));
    let step = [0, 1].map(|i| (to[i] - from[i]).div_ceil(PIECES).max(1));
    // Its smaller sizes are a little blurred: one piece more on each side
    let mut full = Vec::new();
    for y in (from[1]..to[1]).step_by(step[1]) {
        for x in (from[0]..to[0]).step_by(step[0]) {
            let any = (y..(y + step[1]).min(to[1])).any(|y| {
                (x..(x + step[0]).min(to[0])).any(|x| f32::from(picture.rgba[(y * size[0] + x) * 4 + 3]) >= least * 255.0)
            });
            if any {
                let end = |i: usize, at: usize, more: bool| {
                    let at = if more { (at + 2 * step[i]) as f32 } else { at as f32 - step[i] as f32 };
                    ((at / size[i] as f32 - low[i]) / (high[i] - low[i])).clamp(0.0, 1.0)
                };
                full.extend([[false, false], [true, false], [false, true], [true, true]].map(|[r, d]| [end(0, x, r), end(1, y, d)]));
            }
        }
    }
    simpler(around(full), CORNERS)
}

fn mix(a: &Vertex, b: &Vertex, t: f32) -> Vertex {
    fn of<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
    }
    let [low, high] = [a, b].map(|v| v.colour.map(f32::from));
    Vertex {
        place: of(a.place, b.place, t),
        normal: of(a.normal, b.normal, t),
        uv: of(a.uv, b.uv, t),
        uv2: of(a.uv2, b.uv2, t),
        colour: of(low, high, t).map(|c| c.round() as u8),
    }
}

/// Four corners that show an upright box of the picture.
struct Square {
    low: Place,
    high: Place,
    /// Top left, top right, bottom left, bottom right in the picture
    corners: [u32; 4],
    /// Does it go round there as in the picture?
    turned: bool,
}

/// The squares that these triangles are, if they are nothing else.
fn squares(triangles: &[[u32; 3]], uv: impl Fn(u32) -> Place) -> Option<Vec<Square>> {
    let mut found: HashMap<[u32; 4], (Vec<[u32; 3]>, Place, Place)> = HashMap::new();
    for three in triangles {
        let at = three.map(&uv);
        let low = [0, 1].map(|i| at.iter().map(|p| p[i]).fold(f32::MAX, f32::min));
        let high = [0, 1].map(|i| at.iter().map(|p| p[i]).fold(f32::MIN, f32::max));
        let key = [low[0], low[1], high[0], high[1]].map(f32::to_bits);
        found.entry(key).or_insert_with(|| (Vec::new(), low, high)).0.push(*three);
    }
    let square = |(of, low, high): (Vec<[u32; 3]>, Place, Place)| {
        let [a, b] = of[..] else { return None };
        let corner = |at: Place| a.into_iter().chain(b).find(|&i| uv(i) == at);
        let corners = [corner(low)?, corner([high[0], low[1]])?, corner([low[0], high[1]])?, corner(high)?];
        let [a, b] = [a, b].map(|t| cross(uv(t[0]), uv(t[1]), uv(t[2])));
        let whole = (high[0] - low[0]) * (high[1] - low[1]);
        // Both halves, and not one of them twice
        ((a + b).abs() > whole * 1.99 && a * b > 0.0).then_some(Square { low, high, corners, turned: a < 0.0 })
    };
    let mut all: Vec<Square> = found.into_values().map(square).collect::<Option<_>>()?;
    all.sort_by(|a, b| a.low[1].total_cmp(&b.low[1]).then(a.low[0].total_cmp(&b.low[0])));
    Some(all)
}

impl Model {
    /// Cards with pictures that have holes become as small as what is on them. Everything looks as before.
    pub fn trim(&mut self) {
        let mut outlines: HashMap<(usize, [u32; 4]), Vec<Place>> = HashMap::new();
        // (New corners would hang on nothing)
        for mesh in self.meshes.iter_mut().filter(|m| m.skin.is_empty()) {
            let mut indices = Vec::new();
            for part in &mut mesh.parts {
                let old = &mesh.indices[part.indices.start as usize..part.indices.end as usize];
                let from = indices.len() as u32;
                let of = &self.materials[part.material];
                match (of.alpha, of.colour_map) {
                    (Alpha::Cut(cut), Some(map)) if self.pictures.get(map.picture).is_some_and(|p| p.width > 1 && p.height > 1) => {
                        let picture = &self.pictures[map.picture];
                        for card in cards(old, mesh.vertices.len()) {
                            let uv = |i: u32| if map.second { mesh.vertices[i as usize].uv2 } else { mesh.vertices[i as usize].uv };
                            let trimmed = squares(&card, uv).and_then(|squares| {
                                let low = [0, 1].map(|i| squares.iter().map(|s| s.low[i]).fold(f32::MAX, f32::min));
                                let high = [0, 1].map(|i| squares.iter().map(|s| s.high[i]).fold(f32::MIN, f32::max));
                                if low.iter().any(|x| *x < 0.0) || high.iter().any(|x| *x > 1.0) || low[0] >= high[0] || low[1] >= high[1] {
                                    return None;
                                }
                                let key = (map.picture, [low[0], low[1], high[0], high[1]].map(f32::to_bits));
                                let shape = outlines.entry(key).or_insert_with(|| outline(picture, low, high, cut / 4.0));
                                (area(shape) < WORTH).then(|| (squares, low, high, shape.clone()))
                            });
                            let Some((squares, low, high, shape)) = trimmed else {
                                indices.extend(card.into_iter().flatten());
                                continue;
                            };
                            let shape: Vec<Place> =
                                shape.into_iter().map(|p| [0, 1].map(|i| low[i] + p[i] * (high[i] - low[i]))).collect();
                            let mut known: HashMap<[i32; 2], u32> = HashMap::new();
                            for square in squares {
                                let corners = square.corners.map(|i| mesh.vertices[i as usize]);
                                let mut round: Vec<u32> = Vec::new();
                                for at in within(shape.clone(), square.low, square.high) {
                                    let number = *known.entry(at.map(|x| (x * 65536.0).round() as i32)).or_insert_with(|| {
                                        let [x, y] = [0, 1].map(|i| (at[i] - square.low[i]) / (square.high[i] - square.low[i]));
                                        let [a, b, c, d] = &corners;
                                        mesh.vertices.push(mix(&mix(a, b, x), &mix(c, d, x), y));
                                        mesh.vertices.len() as u32 - 1
                                    });
                                    if !round.contains(&number) {
                                        round.push(number);
                                    }
                                }
                                for i in 2..round.len() {
                                    let (b, c) = (round[i - 1], round[i]);
                                    indices.extend(if square.turned { [round[0], c, b] } else { [round[0], b, c] });
                                }
                            }
                        }
                    }
                    _ => indices.extend_from_slice(old),
                }
                part.indices = from..indices.len() as u32;
            }
            mesh.indices = indices;
            mesh.forget();
        }
    }
}

/// Triangles that share corners, in the order in which they come.
fn cards(indices: &[u32], corners: usize) -> Vec<Vec<[u32; 3]>> {
    let mut with: Vec<u32> = (0..corners as u32).collect();
    fn first(with: &mut [u32], mut i: u32) -> u32 {
        while with[i as usize] != i {
            with[i as usize] = with[with[i as usize] as usize];
            i = with[i as usize];
        }
        i
    }
    let triangles = || indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]);
    for three in triangles() {
        let [a, b, c] = three.map(|i| first(&mut with, i));
        let least = a.min(b).min(c);
        [a, b, c].into_iter().for_each(|i| with[i as usize] = least);
    }
    let mut number = HashMap::new();
    let mut all: Vec<Vec<[u32; 3]>> = Vec::new();
    for three in triangles() {
        let card = *number.entry(first(&mut with, three[0])).or_insert_with(|| {
            all.push(Vec::new());
            all.len() - 1
        });
        all[card].push(three);
    }
    all
}

impl crate::Mesh {
    /// Drops the corners that no triangle has.
    fn forget(&mut self) {
        let mut number = vec![u32::MAX; self.vertices.len()];
        let mut left = Vec::new();
        for i in &mut self.indices {
            let new = &mut number[*i as usize];
            if *new == u32::MAX {
                *new = left.len() as u32;
                left.push(self.vertices[*i as usize]);
            }
            *i = *new;
        }
        self.vertices = left;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Map, Material, Mesh, Part};

    /// A bent card of two squares, one above the other, with a round spot in the middle of its picture.
    fn card(radius: f32) -> Model {
        const SIZE: u32 = 64;
        let pixel = |i: u32| {
            let far = ((i % SIZE) as f32 - 31.5).hypot((i / SIZE) as f32 - 31.5);
            [90, 90, 90, if far < radius { 255 } else { 0 }]
        };
        let corner = |x: f32, y: f32| Vertex { place: [x, 1.0 - y, (y - 0.5).abs()], uv: [x, y], ..Vertex::default() };
        let vertices = [0.0, 0.5, 1.0].iter().flat_map(|y| [corner(0.0, *y), corner(1.0, *y)]).collect();
        let indices = vec![2, 3, 0, 0, 3, 1, 4, 5, 2, 2, 5, 3];
        Model {
            meshes: vec![Mesh { vertices, indices, parts: vec![Part { indices: 0..12, material: 0 }], ..Mesh::default() }],
            materials: vec![Material {
                alpha: Alpha::Cut(0.5),
                colour_map: Some(Map { picture: 0, second: false }),
                ..Material::default()
            }],
            pictures: vec![Picture::new(SIZE, SIZE, (0..SIZE * SIZE).flat_map(pixel).collect()).into()],
            bones: Vec::new(),
        }
    }

    fn triangles(model: &Model) -> Vec<[Vertex; 3]> {
        let mesh = &model.meshes[0];
        mesh.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|i| mesh.vertices[t[i] as usize])).collect()
    }

    #[test]
    fn a_card_becomes_as_small_as_its_picture() {
        let mut model = card(16.0);
        let way = |[a, b, c]: &[Vertex; 3]| cross(a.uv, b.uv, c.uv);
        assert!(triangles(&model).iter().all(|t| way(t) < 0.0));
        model.trim();
        let all = triangles(&model);
        let area = -all.iter().map(way).sum::<f32>() / 2.0;
        // (a circle has 0.196 of the card, six corners around it 0.217, and there is some room)
        assert!((0.217..0.29).contains(&area), "{area}");
        assert!(all.iter().all(|t| way(t) < 0.0), "all of them still look the same way");
        assert!(all.len() <= 6 && model.meshes[0].vertices.len() <= 8, "{} triangles", all.len());
        // The bend is where it was
        for v in all.iter().flatten() {
            assert!((v.place[0] - v.uv[0]).abs() < 1e-5 && (v.place[1] - 1.0 + v.uv[1]).abs() < 1e-5);
            assert!((v.place[2] - (v.uv[1] - 0.5).abs()).abs() < 1e-5);
        }
        // Everything that is on the picture is still on the card
        for i in 0..100 {
            let at = [0.5 + 0.25 * (i as f32).sin(), 0.5 + 0.25 * (i as f32).cos()];
            assert!(all.iter().any(|[a, b, c]| [(a, b), (b, c), (c, a)].iter().all(|(a, b)| cross(a.uv, b.uv, at) < 1e-4)), "{at:?}");
        }
    }

    #[test]
    fn a_full_card_stays() {
        let mut model = card(40.0);
        let before = triangles(&model);
        model.trim();
        assert_eq!(triangles(&model), before);
    }

    #[test]
    fn what_is_no_card_stays() {
        let mut model = card(16.0);
        model.meshes[0].indices.truncate(9);
        model.meshes[0].parts[0].indices = 0..9;
        let before = triangles(&model);
        model.trim();
        assert_eq!(triangles(&model), before);
    }
}
