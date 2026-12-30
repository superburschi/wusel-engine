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

/// Up to so many places, the best ones first. `size`: how large somebody is, in the units of the house.
/// `front`: the direction from which most look at it. `fires`: where it burns or smokes.
pub fn spots((mesh, fires): (&Mesh, &[[f32; 3]]), [low, high]: [[f32; 3]; 2], front: [f32; 2], size: f32, most: usize) -> Vec<[f32; 3]> {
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
        let level = normal[1] > 0.95 * long;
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
    let sees = |[x, y, z]: [f32; 3]| ways.iter().filter(|way| !triangles.iter().any(|t| hits(t, [x, y + FACE * size, z], **way))).count();
    let burns = |[x, y, z]: [f32; 3]| fires.iter().any(|f| (f[0] - x).hypot(f[2] - z) < HOT * size && (f[1] - y).abs() < 2.0 * HOT * size);
    let sees = |at| if burns(at) { 0 } else { sees(at) };
    let within = |room| best(&above, wide, (&middle, &sees), room, ([low, high], front, size, most));
    ROOMS.into_iter().map(within).find(|spots| !spots.is_empty()).unwrap_or_default()
}

/// Does somebody who looks that way from there look at the triangle?
fn hits([a, b, c]: &[[f32; 3]; 3], from: [f32; 3], way: [f32; 3]) -> bool {
    let (u, v) = (sub(*b, *a), sub(*c, *a));
    let p = cross(way, v);
    let turned = dot(u, p);
    if turned.abs() < 1e-9 {
        return false;
    }
    let t = sub(from, *a);
    let s = dot(t, p) / turned;
    let q = cross(t, u);
    let r = dot(way, q) / turned;
    s >= 0.0 && r >= 0.0 && s + r <= 1.0 && dot(v, q) / turned > 0.0
}

type Asked = ([[f32; 3]; 2], [f32; 2], f32, usize);

/// The same for people who need so much room.
fn best(above: &[Vec<(f32, bool)>], wide: [usize; 2], (middle, sees): (impl Fn(usize, usize) -> f32, impl Fn([f32; 3]) -> usize), [elbow, head]: [f32; 2], ([low, high], front, size, most): Asked) -> Vec<[f32; 3]> {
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
                    let seen = sees(at);
                    if seen == 0 {
                        continue;
                    }
                    found.push((at, f32::from(u8::from(open)) + 0.2 * seen as f32 + (y - low[1]) / (high[1] - low[1]) + 0.5 * ahead));
                }
            }
        }
    }
    let mut spots: Vec<[f32; 3]> = Vec::new();
    while spots.len() < most
        && let Some((at, _)) = found.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))
    {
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

    const ENDS: [[f32; 3]; 2] = [[-4.0, 0.0, -4.0], [4.0, 10.0, 4.0]];

    /// Otherwise soldiers would stand inside each other, in the air or with their heads in the roof.
    #[test]
    fn there_is_room_for_everybody() {
        let tower = house(&[([-4.0, -4.0], [4.0, 4.0], 0.0), ([-2.0, -2.0], [2.0, 2.0], 8.0)]);
        let spots = spots((&tower, &[]), ENDS, [0.0, 1.0], 1.0, 3);
        assert_eq!(spots.len(), 3);
        for (i, a) in spots.iter().enumerate() {
            assert!((a[1] - 8.0).abs() < 0.01 && a[0].abs() < 1.8 && a[2].abs() < 1.8, "{a:?}");
            assert!(spots[..i].iter().all(|b| (a[0] - b[0]).hypot(a[2] - b[2]) > 1.0));
        }
        // The first one stands in front
        assert!(spots[0][2] > 1.0);
    }

    /// Otherwise nobody would keep watch on the towers of the Romans, whose galleries are narrow.
    #[test]
    fn a_gallery_has_to_do() {
        let gallery = house(&[([-2.0, 1.4], [2.0, 2.0], 7.0), ([-3.0, -3.0], [3.0, 3.0], 8.7)]);
        let roofless = spots((&gallery, &[]), [[-4.0, 0.0, -4.0], [4.0, 8.0, 4.0]], [0.0, 1.0], 1.0, 9);
        assert!(roofless.iter().all(|s| s[1] > 8.6), "the roof is better: {roofless:?}");
        // (nobody stands on its railing)
        let bare = house(&[([-2.0, 1.4], [2.0, 2.0], 7.0), ([-2.0, 2.0], [2.0, 2.3], 7.6)]);
        let there = spots((&bare, &[]), ENDS, [0.0, 1.0], 1.0, 9);
        assert!(!there.is_empty() && there.iter().all(|s| s[1] < 7.1), "{there:?}");
    }

    #[test]
    fn nobody_stands_where_the_roof_is_too_low() {
        let low = house(&[([-2.0, -2.0], [2.0, 2.0], 8.0), ([-3.0, -3.0], [3.0, 3.0], 9.0)]);
        assert!(spots((&low, &[]), ENDS, [0.0, 1.0], 1.0, 9).iter().all(|s| s[1] > 8.9));
        assert!(spots((&house(&[([-0.05, -4.0], [0.05, 4.0], 8.0)]), &[]), ENDS, [0.0, 1.0], 1.0, 9).is_empty());
    }

    /// Otherwise soldiers would stand in the bowl of fire on a temple.
    #[test]
    fn nobody_stands_in_a_fire() {
        let roof = house(&[([-3.0, -3.0], [3.0, 3.0], 8.0)]);
        let there = spots((&roof, &[[0.0, 8.5, 0.0]]), ENDS, [0.0, 1.0], 1.0, 9);
        assert!(!there.is_empty() && there.iter().all(|s| s[0].hypot(s[2]) >= HOT), "{there:?}");
    }
}
