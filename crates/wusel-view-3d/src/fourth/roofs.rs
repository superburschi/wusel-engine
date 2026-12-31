// SPDX-License-Identifier: GPL-3.0-or-later

//! Where soldiers stand on a tower. The files of The Settlers IV have that for its own pictures, the models
//! are others and tell nothing of it: so whatever is level up there, with room for somebody, will do.

use wusel_gpu3d::math::{cross, dot, sub};
use wusel_model::Mesh;

/// How finely the house is looked at, in its own units.
const STEP: f32 = 0.2;
/// The room one needs, against somebody's size: to all sides and over the head. If a house has no such place, less
/// has to do: a gallery below a roof is narrow.
const ROOMS: [[f32; 2]; 3] = [[0.35, 2.0], [0.2, 1.6], [0.0, 1.2]];
/// So close somebody comes to a wall or a railing, and to so many of the [`ROUND`] sides they may fall down,
/// for each of these. Otherwise they stand on a ledge outside, on a post or on the tip of a roof.
const CLOSE: [f32; 3] = [0.3, 0.22, 0.14];
const FALLS: [usize; 3] = [1, 2, 3];
/// To so many sides one looks for a railing
const ROUND: usize = 12;
/// as far as this, at these heights, against somebody's size.
const NEAR: f32 = 0.8;
const RAILS: [f32; 6] = [0.2, 0.32, 0.44, 0.56, 0.7, 0.85];
/// Neither may a leaning wall or a roof touch them further up.
const TOPS: [f32; 2] = [1.1, 1.35];
/// How far it is to the next one, against the same
const APART: f32 = 1.1;
/// So far everybody keeps from a fire, against the same.
const HOT: f32 = 1.6;
/// What is lower than this part of the house is no roof.
const LOW: f32 = 0.45;
/// From here one looks at them: so far aside from the front, and always from as high up as the flat picture.
const SIDES: [f32; 3] = [0.0, -0.9, 0.9];
const DOWN: f32 = 0.75;
/// What one has to see of somebody, against their size
const FACE: f32 = 1.35;

/// Below a roof people are so much smaller, if nobody can stand anywhere else: the galleries are low.
const BELOW: f32 = 0.75;

/// Up to so many places, the best ones first, and how large people are there. `size`: how large somebody is, in the units of the house.
/// `front`: the direction from which most look at it. `fires`: where it burns or smokes.
pub fn spots((mesh, fires): (&Mesh, &[[f32; 3]]), [low, high]: [[f32; 3]; 2], front: [f32; 2], size: f32, most: usize) -> (Vec<[f32; 3]>, f32) {
    let wide = [0, 2].map(|i| (((high[i] - low[i]) / STEP).ceil() as usize).clamp(1, 400));
    // All that is above each place, and whether it is level
    let mut triangles: Vec<[[f32; 3]; 3]> = Vec::with_capacity(mesh.indices.len() / 3);
    let mut above: Vec<Vec<(f32, bool)>> = vec![Vec::new(); wide[0] * wide[1]];
    let middle = |i: usize, axis: usize| low[2 * axis] + (i as f32 + 0.5) * STEP;
    for corners in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[corners[i] as usize].place);
        triangles.push([a, b, c]);
        let ([ux, uy, uz], [vx, vy, vz]) = ([0, 1, 2].map(|i| b[i] - a[i]), [0, 1, 2].map(|i| c[i] - a[i]));
        let normal = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
        let long = normal.iter().map(|n| n * n).sum::<f32>().sqrt();
        if normal[1].abs() < 1e-6 {
            continue;
        }
        let level = normal[1] > 0.985 * long;
        let [xs, zs] = [0, 2].map(|i| {
            let (from, to) = (a[i].min(b[i]).min(c[i]), a[i].max(b[i]).max(c[i]));
            let cell = |at: f32| ((at - low[i]) / STEP).max(0.0) as usize;
            cell(from)..(cell(to) + 1).min(wide[i / 2])
        });
        for x in xs {
            for z in zs.clone() {
                let [px, pz] = [middle(x, 0) - a[0], middle(z, 1) - a[2]];
                let [s, t] = [px * vz - pz * vx, ux * pz - uz * px].map(|n| n / (ux * vz - uz * vx));
                if s >= 0.0 && t >= 0.0 && s + t <= 1.0 {
                    above[x * wide[1] + z].push((a[1] + s * uy + t * vy, level));
                }
            }
        }
    }
    let ways = SIDES.map(|side: f32| {
        let (sin, cos) = side.sin_cos();
        [(front[0] * cos - front[1] * sin) * DOWN.cos(), DOWN.sin(), (front[0] * sin + front[1] * cos) * DOWN.cos()]
    });
    // From how many sides one sees who stands there
    let sees = |[x, y, z]: [f32; 3], size: f32| ways.iter().filter(|way| !triangles.iter().any(|t| hits(t, [x, y + FACE * size, z], **way))).count();
    let burns = |[x, y, z]: [f32; 3]| fires.iter().any(|f| (f[0] - x).hypot(f[2] - z) < HOT * size && (f[1] - y).abs() < 2.0 * HOT * size);
    // How far it is to what is beside somebody, and to how many sides they would fall down
    let beside = |[x, y, z]: [f32; 3], size: f32| {
        let far = NEAR * size;
        let near: Vec<_> = triangles.iter().filter(|t| {
            let ends = |i: usize| t.iter().fold((f32::MAX, f32::MIN), |(least, most), c| (least.min(c[i]), most.max(c[i])));
            let within = |i: usize, from: f32, to: f32| ends(i).0 <= to && ends(i).1 >= from;
            within(0, x - far, x + far) && within(1, y, y + 1.7 * size) && within(2, z - far, z + far)
        }).collect();
        let (mut close, mut falls) = (far, 0);
        for i in 0..ROUND {
            let (sin, cos) = (i as f32 * std::f32::consts::TAU / ROUND as f32).sin_cos();
            let free = |parts: &[f32]| {
                let to = |part: &f32| near.iter().filter_map(|t| reach(t, [x, y + part * size, z], [cos, 0.0, sin])).fold(far, f32::min);
                parts.iter().map(to).fold(far, f32::min)
            };
            let rail = free(&RAILS);
            close = close.min(rail).min(free(&TOPS));
            // Is there no floor any more somewhere before that?
            let deep = |part: f32| {
                let at = [(x + cos * part * size - low[0]) / STEP, (z + sin * part * size - low[2]) / STEP];
                let on = |i: usize| at[i] >= 0.0 && (at[i] as usize) < wide[i];
                let floor = |(h, level): &(f32, bool)| *level && (y - 0.35 * size..y + 0.35 * size).contains(h);
                !(on(0) && on(1)) || !above[at[0] as usize * wide[1] + at[1] as usize].iter().any(floor)
            };
            falls += usize::from([0.35, 0.5, 0.65].into_iter().any(|part| part * size < rail && deep(part)));
        }
        (close / size, falls)
    };
    let roofed = |[x, y, z]: [f32; 3]| above[((x - low[0]) / STEP) as usize * wide[1] + ((z - low[2]) / STEP) as usize].iter().any(|(h, _)| *h > y + size);
    let within = |(i, below): (usize, bool)| {
        let size = if below { BELOW * size } else { size };
        // (below a roof one sees them only from the side: rather near the railing than in the middle of the room)
        let seen = |at: [f32; 3]| match below {
            _ if burns(at) => None,
            true => Some(at[0].hypot(at[2]) / size).filter(|_| roofed(at)),
            false => Some(sees(at, size)).filter(|n| *n > 0).map(|n| 0.2 * n as f32),
        };
        let stands = |at| Some(beside(at, size)).is_some_and(|(close, falls)| close >= CLOSE[i] && falls <= if below { 0 } else { FALLS[i] });
        (best(&above, wide, (&middle, &seen, &stands), ROOMS[i], ([low, high], front, size, most)), if below { BELOW } else { 1.0 })
    };
    let ways = [(0, false), (1, false), (2, false), (2, true)].into_iter();
    ways.map(within).find(|(spots, _)| !spots.is_empty()).unwrap_or((Vec::new(), 1.0))
}

/// Does somebody who looks that way from there look at the triangle?
fn hits(triangle: &[[f32; 3]; 3], from: [f32; 3], way: [f32; 3]) -> bool {
    reach(triangle, from, way).is_some()
}

/// How far away is it?
fn reach([a, b, c]: &[[f32; 3]; 3], from: [f32; 3], way: [f32; 3]) -> Option<f32> {
    let (u, v) = (sub(*b, *a), sub(*c, *a));
    let p = cross(way, v);
    let turned = dot(u, p);
    if turned.abs() < 1e-9 {
        return None;
    }
    let t = sub(from, *a);
    let s = dot(t, p) / turned;
    let q = cross(t, u);
    let r = dot(way, q) / turned;
    let far = dot(v, q) / turned;
    (s >= 0.0 && r >= 0.0 && s + r <= 1.0 && far > 0.0).then_some(far)
}

type Asked = ([[f32; 3]; 2], [f32; 2], f32, usize);

/// The same for people who need so much room.
fn best(above: &[Vec<(f32, bool)>], wide: [usize; 2], (middle, sees, stands): (impl Fn(usize, usize) -> f32, impl Fn([f32; 3]) -> Option<f32>, impl Fn([f32; 3]) -> bool), [elbow, head]: [f32; 2], ([low, high], front, size, most): Asked) -> Vec<[f32; 3]> {
    // Is that a floor, with nothing over it?
    let free = |x: usize, z: usize, y: f32| {
        let here = &above[x * wide[1] + z];
        here.iter().any(|(h, level)| *level && (h - y).abs() < 0.15 * size) && !here.iter().any(|(h, _)| *h > y + 0.15 * size && *h < y + head * size)
    };
    // Or the top of a railing, with the floor right beside it?
    let step = (0.3 * size / STEP).ceil() as usize;
    let railing = |x: usize, z: usize, y: f32| {
        let beside = (x.saturating_sub(step)..=(x + step).min(wide[0] - 1)).flat_map(|x| (z.saturating_sub(step)..=(z + step).min(wide[1] - 1)).map(move |z| (x, z)));
        beside.into_iter().any(|(x, z)| above[x * wide[1] + z].iter().any(|(h, level)| *level && (0.2 * size..0.9 * size).contains(&(y - h))))
    };
    let elbow = (elbow * size / STEP).ceil() as usize;
    let least = low[1].max(0.0) + LOW * (high[1] - low[1].max(0.0));
    let mut found: Vec<([f32; 3], f32)> = Vec::new();
    for x in elbow..wide[0].saturating_sub(elbow) {
        for z in elbow..wide[1].saturating_sub(elbow) {
            for (y, _) in above[x * wide[1] + z].iter().filter(|(y, level)| *level && *y > least) {
                let round = (x - elbow..=x + elbow).flat_map(|x| (z - elbow..=z + elbow).map(move |z| (x, z)));
                if round.into_iter().all(|(x, z)| free(x, z, *y)) && !railing(x, z, *y) {
                    let at = [middle(x, 0), *y, middle(z, 1)];
                    // Under the open sky everybody sees them, in front as well
                    let open = !above[x * wide[1] + z].iter().any(|(h, _)| *h > y + head * size);
                    let ahead = (at[0] * front[0] + at[2] * front[1]) / (high[0] - low[0]).max(high[2] - low[2]);
                    let Some(seen) = sees(at) else { continue };
                    found.push((at, f32::from(u8::from(open)) + seen + (y - low[1]) / (high[1] - low[1]) + 0.5 * ahead));
                }
            }
        }
    }
    let mut spots: Vec<[f32; 3]> = Vec::new();
    while spots.len() < most
        && let Some((at, _)) = found.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))
    {
        if !stands(at) {
            found.retain(|(other, _)| *other != at);
            continue;
        }
        spots.push(at);
        found.retain(|(other, _)| (other[0] - at[0]).hypot(other[2] - at[2]).max((other[1] - at[1]).abs() / 2.0) > APART * size);
    }
    spots
}

#[cfg(test)]
mod tests {
    use super::*;
    use wusel_model::Vertex;

    /// Level squares at a height.
    fn house(squares: &[([f32; 2], [f32; 2], f32)]) -> Mesh {
        let mut mesh = Mesh::default();
        for ([x0, z0], [x1, z1], y) in squares {
            let first = mesh.vertices.len() as u32;
            mesh.vertices.extend([[*x0, *y, *z0], [*x0, *y, *z1], [*x1, *y, *z1], [*x1, *y, *z0]].map(|place| Vertex { place, ..Vertex::default() }));
            mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        }
        mesh
    }

    /// Walls between two corners each, from a height to a height.
    fn walls(mut mesh: Mesh, walls: &[([f32; 2], [f32; 2], [f32; 2])]) -> Mesh {
        for ([x0, z0], [x1, z1], [y0, y1]) in walls {
            let first = mesh.vertices.len() as u32;
            mesh.vertices.extend([[*x0, *y0, *z0], [*x0, *y1, *z0], [*x1, *y1, *z1], [*x1, *y0, *z1]].map(|place| Vertex { place, ..Vertex::default() }));
            mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        }
        mesh
    }

    /// The four sides of a square around the middle, so far from it.
    fn round(far: f32, heights: [f32; 2]) -> [([f32; 2], [f32; 2], [f32; 2]); 4] {
        let corners = [[-far, -far], [far, -far], [far, far], [-far, far]];
        [0, 1, 2, 3].map(|i| (corners[i], corners[(i + 1) % 4], heights))
    }

    const ENDS: [[f32; 3]; 2] = [[-4.0, 0.0, -4.0], [4.0, 10.0, 4.0]];

    /// Otherwise soldiers would stand inside each other, in the air or with their heads in the roof.
    #[test]
    fn there_is_room_for_everybody() {
        let tower = house(&[([-4.0, -4.0], [4.0, 4.0], 0.0), ([-2.0, -2.0], [2.0, 2.0], 8.0)]);
        let (spots, _) = spots((&tower, &[]), ENDS, [0.0, 1.0], 1.0, 3);
        assert_eq!(spots.len(), 3);
        for (i, a) in spots.iter().enumerate() {
            assert!((a[1] - 8.0).abs() < 0.01 && a[0].abs() < 1.8 && a[2].abs() < 1.8, "{a:?}");
            assert!(spots[..i].iter().all(|b| (a[0] - b[0]).hypot(a[2] - b[2]) > 1.0));
        }
        // The first one stands in front
        assert!(spots[0][2] > 1.0);
    }

    /// Otherwise nobody would keep watch on the towers of the Romans, whose galleries are narrow, or they would
    /// stand in front of the railing.
    #[test]
    fn a_gallery_has_to_do() {
        // A room with a gallery round it, its railing, a ledge outside of that and a roof over everything
        let floors = house(&[([-2.8, -2.8], [2.8, 2.8], 7.0)]);
        let tower = walls(floors, &[round(1.7, [7.0, 10.0]), round(2.42, [7.0, 7.7])].concat());
        let (open, large) = spots((&tower, &[]), ENDS, [0.0, 1.0], 1.0, 9);
        assert!(!open.is_empty() && large == 1.0);
        let inside = |s: &[f32; 3]| s[0].abs().max(s[2].abs()) < 2.42;
        assert!(open.iter().all(inside), "in front of the railing: {open:?}");
        // Below a roof that nobody can stand on they are smaller, and near the railing
        let first = tower.vertices.len() as u32;
        let tip = [[-3.5, 8.8, -3.5], [-3.5, 8.8, 3.5], [3.5, 8.8, 3.5], [3.5, 8.8, -3.5], [0.0, 12.0, 0.0]];
        let mut roofed = tower;
        roofed.vertices.extend(tip.map(|place| Vertex { place, ..Vertex::default() }));
        roofed.indices.extend([0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4].map(|i| first + i));
        let (below, small) = spots((&roofed, &[]), [ENDS[0], [4.0, 12.0, 4.0]], [0.0, 1.0], 1.0, 9);
        assert!(!below.is_empty() && small == BELOW, "{below:?}");
        assert!(below.iter().all(|s| inside(s) && s[0].abs().max(s[2].abs()) > 1.7), "{below:?}");
    }

    /// Otherwise they stand on the corner posts of the Romans' barracks and on the tips of the Mayas' roofs.
    #[test]
    fn nobody_stands_on_a_post() {
        let post = house(&[([-0.5, -0.5], [0.5, 0.5], 8.0)]);
        assert!(spots((&post, &[]), ENDS, [0.0, 1.0], 1.0, 9).0.is_empty());
        let ledge = house(&[([-3.0, 2.0], [3.0, 2.5], 8.0)]);
        assert!(spots((&walls(ledge, &[([-3.0, 2.0], [3.0, 2.0], [8.0, 10.0])]), &[]), ENDS, [0.0, 1.0], 1.0, 9).0.is_empty());
    }

    #[test]
    fn nobody_stands_where_the_roof_is_too_low() {
        let low = house(&[([-2.0, -2.0], [2.0, 2.0], 8.0), ([-3.0, -3.0], [3.0, 3.0], 9.0)]);
        assert!(spots((&low, &[]), ENDS, [0.0, 1.0], 1.0, 9).0.iter().all(|s| s[1] > 8.9));
        assert!(spots((&house(&[([-0.05, -4.0], [0.05, 4.0], 8.0)]), &[]), ENDS, [0.0, 1.0], 1.0, 9).0.is_empty());
    }

    /// Otherwise soldiers would stand in the bowl of fire on a temple.
    #[test]
    fn nobody_stands_in_a_fire() {
        let roof = house(&[([-3.0, -3.0], [3.0, 3.0], 8.0)]);
        let (there, _) = spots((&roof, &[[0.0, 8.5, 0.0]]), ENDS, [0.0, 1.0], 1.0, 9);
        assert!(!there.is_empty() && there.iter().all(|s| s[0].hypot(s[2]) >= HOT), "{there:?}");
    }
}
