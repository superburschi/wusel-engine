// SPDX-License-Identifier: GPL-3.0-or-later

//! Which repetitions of a map a picture shows anything of: of a dozen that are near enough it is mostly
//! one or two, and nobody needs to go through everything there is for the others.

use wusel_land::{DEEP, Shape};

use crate::land::{Round, rounds};
use crate::math::{Vec3, dot};
use crate::shade::Sun;
use crate::View;

/// How far a map leans to the east, for each unit to the south: see [`Shape::at`].
const LEAN: f32 = -0.5 / DEEP;

/// Where many things are: a box around them that leans to the side as the map does.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Span {
    low: Vec3,
    high: Vec3,
}

impl Span {
    pub fn new(balls: impl Iterator<Item = (Vec3, f32)>) -> Span {
        let mut span = Span { low: [f32::MAX; 3], high: [f32::MIN; 3] };
        for ([x, y, z], radius) in balls {
            let at = [x - z * LEAN, y, z];
            let wide = [radius * (1.0 - LEAN), radius, radius];
            for i in 0..3 {
                span.low[i] = span.low[i].min(at[i] - wide[i]);
                span.high[i] = span.high[i].max(at[i] + wide[i]);
            }
        }
        span
    }

    /// How far it reaches that way, at least and at most.
    fn along(&self, [a, b, c]: Vec3) -> [f32; 2] {
        let way = [a, b, c + a * LEAN];
        (0..3).fold([0.0; 2], |[least, most], i| {
            let (from, to) = (way[i] * self.low[i], way[i] * self.high[i]);
            [least + from.min(to), most + from.max(to)]
        })
    }

    /// The repetitions in which something of it could be in the picture, or throw a shadow into it.
    pub fn rounds(&self, shape: &Shape, view: &View, suns: &[Sun], far: f32) -> Vec<Round> {
        if self.low[1] > self.high[1] {
            return Vec::new();
        }
        let (at, far) = view.reach(far);
        let mut all = rounds(shape, [at[0], at[2]], far);
        let planes = view.edges().0.map(|[a, b, c, d]| ([a, b, c], self.along([a, b, c])[1] + d));
        let suns: Vec<_> = suns.iter().filter(|sun| sun.new).map(|sun| {
            sun.room().map(|(way, room)| (way, self.along(way).map(|n| n - dot(sun.middle, way)), room))
        }).collect();
        all.retain(|round| {
            let moved = [round.moved[0], 0.0, round.moved[1]];
            let seen = || planes.iter().all(|(way, most)| most + dot(*way, moved) > 0.0);
            let shades = |sun: &[(Vec3, [f32; 2], [f32; 2]); 3]| {
                sun.iter().all(|(way, [least, most], [from, to])| {
                    let further = dot(*way, moved);
                    most + further > *from && least + further < *to
                })
            };
            seen() || suns.iter().any(shades)
        });
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Eye, Suns};

    /// Whatever ball is seen in a repetition, or throws a shadow, is in one that is not left out.
    #[test]
    fn no_repetition_is_left_out_that_shows_something() {
        let shape = Shape { columns: 64, rows: 48, field: 6.0, round: Some(24) };
        let mut dice = 7_u32;
        let mut any = |most: f32| {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (dice >> 8) as f32 / (1 << 24) as f32 * most
        };
        let balls: Vec<_> = (0..300).map(|_| {
            let [x, z] = shape.at(any(64.0), any(48.0));
            ([x, any(30.0), z], any(9.0))
        }).collect();
        let span = Span::new(balls.iter().copied());
        let (mut kept, mut near, mut seen) = (0, 0, 0);
        for _ in 0..60 {
            let eye = Eye { place: [any(600.0) - 100.0, 8.0 + any(90.0), any(500.0) - 100.0], turn: any(6.3), tilt: -any(1.5), angle: 0.7 };
            let view = eye.view(1.6);
            let suns = Suns::new(&view, [-0.62, 0.62, 0.48], (170.0, 1024), true, [None; 2]);
            let all = rounds(&shape, [view.eye[0], view.eye[2]], 500.0);
            let few = span.rounds(&shape, &view, &suns.all, 500.0);
            (near, kept) = (near + all.len(), kept + few.len());
            for round in &all {
                let there = balls.iter().any(|(middle, radius)| {
                    let middle = [middle[0] + round.moved[0], middle[1], middle[2] + round.moved[1]];
                    view.edges().see(middle, *radius) || suns.all.iter().any(|sun| sun.new && sun.hits(middle, *radius))
                });
                assert!(!there || few.contains(round), "{round:?} of {eye:?}");
                seen += usize::from(there);
            }
        }
        assert!(seen > 60 && kept * 3 < near * 2 && kept * 4 < seen * 5, "{kept} of {near} are kept, and {seen} show something");
        assert!(Span::new(std::iter::empty()).rounds(&shape, &Eye::around([0.0; 3], 50.0, 0.0, -0.8, 0.7).view(1.6), &[], 500.0).is_empty());
    }
}
