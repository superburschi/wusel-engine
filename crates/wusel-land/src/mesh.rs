// SPDX-License-Identifier: GPL-3.0-or-later

//! The land as a net that a card makes triangles of, and where its grass grows.


use crate::{Area, LAYERS, Land, Mix, Shape, WOOD, chance};

/// The land at every corner of a net over the fields, row by row: so a card can make triangles of
/// any size of it. A map that goes round has its first row once more after the last one, moved as
/// one is moved who goes round; its columns begin again by themselves.
#[derive(Clone, Debug, Default)]
pub struct Net {
    /// Corners for a field, each way
    pub parts: i32,
    /// Corners in a row, and rows
    pub columns: i32,
    pub rows: i32,
    /// How high the ground and the water are. Where no water is near, it is said to be in the ground
    pub heights: Vec<[f32; 2]>,
    /// Where the ground looks, to the east and to the south; 1 in the middle of a river, 0 in lakes
    /// and the sea; how open to the sky it is
    pub faces: Vec<[f32; 4]>,
    /// How much of each of [`LAYERS`], then how much it is below trees and how withered
    pub mixes: Vec<[u8; 12]>,
}

/// Some blades of grass.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Tuft {
    pub place: [f32; 3],
    /// The ground's, from -127 to 127; last: is there a flower?
    pub normal: [i8; 4],
    /// Any number, how high, how dry, how many of the others come before it
    pub look: [u8; 4],
}

impl Tuft {
    /// Tells each one of a square how many of them come before it: any part from the front is as good as
    /// the whole, only thinner.
    pub fn count(tufts: &mut [Tuft]) {
        let count = tufts.len().max(1) as f32;
        (0..).zip(tufts).for_each(|(i, t): (u32, _)| t.look[3] = byte(i as f32 / count));
    }
}

/// As [`Net::mixes`] has it.
fn told(mix: &Mix, withered: f32) -> [u8; 12] {
    std::array::from_fn(|i| {
        byte(match i {
            10 => mix[WOOD],
            11 => withered,
            _ => mix[i],
        })
    })
}

fn byte(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * 255.0).round() as u8
}

impl Land {
    /// Rows and columns of fields; a map that ends has none behind its last nodes.
    pub fn fields(&self) -> (i32, i32) {
        let less = i32::from(self.shape.round.is_none());
        (self.shape.columns - less, self.shape.rows - less)
    }

    /// Everything a card has to know about it, `parts` corners for each field.
    pub fn net(&self, parts: i32) -> Net {
        let [columns, rows] = self.corners(parts);
        // The heights of a large map take a while: on all cores
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get()) as i32;
        let each = (rows + cores - 1) / cores;
        let some = |from: i32| self.part(parts, Area { from: [0, from], to: [columns - 1, rows.min(from + each) - 1] });
        let mut net = Net { parts, columns, rows, ..Net::default() };
        std::thread::scope(|scope| {
            let some = &some;
            let running: Vec<_> = (0..rows).step_by(each as usize).map(|from| scope.spawn(move || some(from))).collect();
            for part in running {
                let part = part.join().expect("a part of the land");
                net.heights.extend(part.heights);
                net.faces.extend(part.faces);
                net.mixes.extend(part.mixes);
            }
        });
        net
    }

    /// Corners of its net in a row, and rows.
    pub fn corners(&self, parts: i32) -> [i32; 2] {
        let (columns, rows) = self.fields();
        [columns * parts + i32::from(self.shape.round.is_none()), rows * parts + 1]
    }

    /// Only these corners of the net.
    pub fn part(&self, parts: i32, area: Area) -> Net {
        let fine = 1.0 / parts as f32;
        let [columns, rows] = area.size();
        let mut net = Net { parts, columns, rows, ..Net::default() };
        for (c, r) in area.all() {
            let (u, v) = (c as f32 * fine, r as f32 * fine);
            let here = self.here(u, v);
            let level = here.level.filter(|l| *l > f32::MIN).unwrap_or(here.height - 1.0);
            let [x, _, z] = self.normal([u, v], fine);
            net.heights.push([here.height, level]);
            net.faces.push([x, z, here.river, here.open]);
            net.mixes.push(told(&here.mix, here.withered));
        }
        net
    }

    /// Of the same corners only [`Net::mixes`]: that is much less work.
    pub fn looks(&self, parts: i32, area: Area) -> Vec<[u8; 12]> {
        let fine = 1.0 / parts as f32;
        let at = |(c, r): (i32, i32)| {
            let spot = self.shape.spot(c as f32 * fine, r as f32 * fine);
            let (mix, withered) = self.look(&spot, spot.corners.map(|c| self.shape.index(c)));
            told(&mix, withered)
        };
        area.all().map(at).collect()
    }

    /// Which corners of the net are others when these nodes are.
    pub fn stirred(&self, parts: i32, area: Area) -> Vec<Area> {
        // (up to the next nodes, and one more: a slope is that between its neighbours)
        let area = area.further(1).finer(parts).further(1);
        let [columns, rows] = self.corners(parts);
        let Some(skew) = self.shape.round else {
            return Shape { columns, rows, ..self.shape }.pieces(area);
        };
        let shape = self.shape.finer(parts);
        // The first row is there once more after the last one
        let again = shape.pieces(area).into_iter().filter(|a| a.from[1] == 0).flat_map(|a| {
            let moved = |c: i32| c + skew * parts;
            Shape { rows: 1, round: Some(0), ..shape }.pieces(Area { from: [moved(a.from[0]), 0], to: [moved(a.to[0]), 0] })
        });
        let again: Vec<_> = again.map(|a| Area { from: [a.from[0], rows - 1], to: [a.to[0], rows - 1] }).collect();
        shape.pieces(area).into_iter().chain(again).collect()
    }

    /// The sea around a map that ends, as far as one can see: the corners of the map and four far
    /// away, both from the upper left one clockwise, and how high the water is.
    pub fn sea(&self) -> Option<([[f32; 2]; 8], f32)> {
        const FAR: f32 = 6000.0;
        if self.shape.round.is_some() {
            return None;
        }
        let (columns, rows) = self.fields();
        let (right, low) = (columns as f32, rows as f32);
        let edge = (0..columns).flat_map(|c| [(c, 0), (c, rows)]).chain((0..rows).flat_map(|r| [(0, r), (columns, r)]));
        let levels = edge.filter_map(|node| self.levels[self.shape.index(node)]);
        let level = levels.fold(f32::MAX, f32::min);
        if level == f32::MAX {
            return None;
        }
        let [a, b, c, d] = [[0.0, 0.0], [right, 0.0], [right, low], [0.0, low]].map(|[u, v]| self.shape.at(u, v));
        let middle = [0, 1].map(|i| (a[i] + b[i] + c[i] + d[i]) / 4.0);
        let away = [[-FAR, -FAR], [FAR, -FAR], [FAR, FAR], [-FAR, FAR]];
        let [e, f, g, h] = away.map(|a| [middle[0] + a[0], middle[1] + a[1]]);
        Some(([a, b, c, d, e, f, g, h], level))
    }

    fn normal(&self, [u, v]: [f32; 2], fine: f32) -> [f32; 3] {
        let e = fine * 0.6;
        // Along the columns and along the rows, which lean to the left
        let [east, down] = [[e, 0.0], [0.0, e]].map(|[du, dv]| {
            let [a, b] = [1.0, -1.0].map(|k| self.high(u + k * du, v + k * dv));
            (a - b) / (2.0 * e * self.shape.field)
        });
        let south = (down + east / 2.0) / crate::DEEP;
        let length = (east * east + south * south + 1.0).sqrt();
        [-east / length, 1.0 / length, -south / length]
    }

    /// Grass on the square `side` wide whose corner is (`x`, `z`) times that: at most `most` tufts
    /// on a unit. Any first part of them covers the square evenly.
    pub fn tufts(&self, (x, z): (i32, i32), side: f32, most: f32) -> Vec<Tuft> {
        let seed = (x as u32).wrapping_mul(73_856_093) ^ (z as u32).wrapping_mul(19_349_663);
        let mut tufts = Vec::new();
        for i in 0..(side * side * most) as u32 {
            let dice = |k: u32| chance(seed.wrapping_add(i * 8 + k));
            // (steps of the golden ratio in two directions leave no holes)
            let (a, b) = (i as f32 * 0.754_877_7 + dice(0) * 0.02, i as f32 * 0.569_840_3 + dice(1) * 0.02);
            let at = [(x as f32 + a.fract()) * side, (z as f32 + b.fract()) * side];
            let [u, v] = self.shape.grid(at[0], at[1]);
            let (columns, rows) = self.fields();
            if self.shape.round.is_none() && !(0.0..columns as f32).contains(&u)
                || self.shape.round.is_none() && !(0.0..rows as f32).contains(&v)
            {
                continue;
            }
            let here = self.here(u, v);
            let [meadow, steppe, swamp, ..] = here.mix;
            let much = (meadow - 0.25) * 1.33 + 0.4 * steppe + 0.25 * swamp - 0.55 * here.mix[WOOD];
            let much = much * (1.0 - 0.5 * here.withered);
            let much = much * (1.0 - here.worn) - 0.25 * here.worn;
            let dry = here.level.is_none_or(|level| here.height > level + 0.03 * self.shape.field);
            if dice(2) > much || !dry {
                continue;
            }
            let normal = self.normal([u, v], 0.25).map(|n| (n * 127.0) as i8);
            let flower = here.withered < 0.5 && dice(3) < 0.012 + 0.06 * here.mix[LAYERS.len()];
            tufts.push(Tuft {
                place: [at[0], here.height, at[1]],
                normal: [normal[0], normal[1], normal[2], i8::from(flower) * 127],
                look: [byte(dice(4)), byte(0.35 + 0.65 * much * (0.6 + 0.4 * dice(5))), byte(steppe.max(here.withered)), 0],
            });
        }
        Tuft::count(&mut tufts);
        tufts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cover, Ground};

    fn half_water(round: Option<i32>) -> Land {
        let shape = Shape { columns: 12, rows: 10, field: 2.0, round };
        let ground = |i: usize| [if i % 12 < 6 { Ground::Meadow } else { Ground::Water }; 2];
        Land::new(shape, vec![1.0; 120], Cover::Triangles((0..120).map(ground).collect()), &[])
    }

    #[test]
    fn a_net_goes_round() {
        let land = half_water(Some(5));
        let net = land.net(2);
        assert_eq!((net.columns, net.rows), (24, 21));
        assert_eq!([net.heights.len(), net.faces.len(), net.mixes.len()], [24 * 21; 3]);
        // The last row is the first one, seen from five fields further left
        for c in 0..24 {
            let (first, last) = (net.heights[c], net.heights[20 * 24 + (c + 10) % 24]);
            assert!((0..2).all(|i| (first[i] - last[i]).abs() < 1e-3), "{c}: {first:?} {last:?}");
        }
        // Meadow on the left, water on the right
        let at = |c: usize| (net.heights[10 * 24 + c], net.mixes[10 * 24 + c]);
        assert!(at(6).0[1] < at(6).0[0] && at(6).1[0] > 200);
        assert!(at(18).0[1] > at(18).0[0] + 0.5 && at(18).1[3] > 200);
    }

    #[test]
    fn a_map_ends_in_the_sea() {
        let land = half_water(None);
        let net = land.net(1);
        assert_eq!((net.columns, net.rows), (12, 10));
        let (corners, level) = land.sea().expect("a sea");
        assert_eq!(corners[2], land.shape.at(11.0, 9.0));
        assert!(level < 1.0);
        assert!(half_water(Some(0)).sea().is_none());
    }

    /// Otherwise the land around the Dark Tribe would be as green as before, or stay grey for ever.
    #[test]
    fn what_has_withered_is_told() {
        let mut land = half_water(Some(0));
        let told = |land: &Land| land.net(1).mixes[3 * 12 + 2];
        assert_eq!(told(&land)[11], 0);
        land.wither((2, 3), true);
        assert_eq!((told(&land)[11], told(&land)[0]), (255, 255));
        // Two of the six triangles beside it
        assert_eq!(land.net(1).mixes[3 * 12 + 3][11], 85);
        assert!(!land.touched().is_empty());
        land.wither((2, 3), true);
        assert!(land.touched().is_empty(), "nothing is new");
        land.wither((2, 3), false);
        assert_eq!(told(&land)[11], 0);
    }

    #[test]
    fn grass_grows_on_meadows() {
        let land = half_water(None);
        let on = |c, r| {
            let [x, z] = land.shape.place((c, r));
            land.tufts(((x / 2.0).floor() as i32, (z / 2.0).floor() as i32), 2.0, 20.0)
        };
        let meadow = on(3, 2);
        assert!(meadow.len() > 60, "{}", meadow.len());
        assert!(meadow.iter().all(|t| (t.place[1] - 1.0).abs() < 0.2 && t.normal[1] > 100));
        assert!(on(9, 2).is_empty());
        assert!(on(-5, 2).is_empty());
    }
}
