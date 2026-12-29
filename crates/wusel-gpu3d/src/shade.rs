// SPDX-License-Identifier: GPL-3.0-or-later

//! The world as the sun sees it: what it does not see lies in the shade.

use crate::View;
use crate::camera::Edges;
use crate::math::{Matrix, Vec3, add, cross, dot, sub, times, unit};

/// A fine one for what is close, a coarse one for the rest.
pub const LAYERS: usize = 2;

/// Radii between the middle and the highest thing that still throws a shadow in.
const HIGH: f32 = 8.0;

/// One picture of the sun.
#[derive(Clone, Copy, Debug)]
pub struct Sun {
    /// From the world to it
    pub(crate) matrix: Matrix,
    /// Size of its pixels in the world
    pub(crate) pixel: f32,
    /// Has it to be painted for the next picture?
    pub(crate) new: bool,
    /// The ball that is lit there
    middle: Vec3,
    radius: f32,
    /// On it to the right and up, and to the sun
    ways: [Vec3; 3],
    /// The picture of the viewer, if it is painted for that one alone
    edges: Option<Edges>,
}

impl Sun {
    /// `side`: pixels of the picture, each way.
    fn new((middle, radius): (Vec3, f32), to: Vec3, side: u32) -> Sun {
        let right = unit(cross(if to[1].abs() < 0.99 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] }, to));
        let up = cross(to, right);
        // Whole pixels only, or edges would crawl while the camera moves
        let pixel = 2.0 * radius / side as f32;
        let whole = |along: Vec3| (dot(middle, along) / pixel).round() * pixel;
        let column = |i: usize| {
            [right[i] / radius, up[i] / radius, -to[i] / (2.0 * HIGH * radius), 0.0]
        };
        let deep = 0.5 + dot(middle, to) / (2.0 * HIGH * radius);
        let last = [-whole(right) / radius, -whole(up) / radius, deep, 1.0];
        let matrix = Matrix([column(0), column(1), column(2), last]);
        Sun { matrix, pixel, new: true, middle, radius, ways: [right, up, to], edges: None }
    }

    /// Could anything of a ball throw a shadow into what is lit here?
    pub(crate) fn hits(&self, middle: Vec3, radius: f32) -> bool {
        let way = sub(middle, self.middle);
        let [x, y, high] = self.ways.map(|w| dot(way, w));
        let room = self.radius + radius;
        // (ground at a slant is a little lower than the ball)
        x.abs() < room
            && y.abs() < room
            && high > -room - self.radius
            && self.edges.is_none_or(|edges| {
                // Its shadow falls so far at most
                let long = (high + room + self.radius).max(0.0);
                edges.pass(middle, radius, times(self.ways[2], -long))
            })
    }
}

/// The pictures of the sun for one of the viewer.
#[derive(Clone, Copy, Debug)]
pub struct Suns {
    pub(crate) all: [Sun; LAYERS],
    pub(crate) to: Vec3,
}

/// The coarse picture shows so much more than is needed, and so stays good for a while.
const MORE: f32 = 0.15;

impl Suns {
    /// `reach`: how far from an eye in the world shadows are drawn; `side`: pixels of a picture. `last`: the coarse picture as it was
    /// painted last, if what it shows is still the same.
    pub(crate) fn new(view: &View, to: Vec3, (reach, side): (f32, u32), last: Option<Sun>) -> Suns {
        let to = unit(to);
        if let Some(ball) = view.ground {
            // A view from far above needs only one
            let one = Sun { edges: Some(view.edges()), ..Sun::new(ball, to, side) };
            return Suns { all: [one, Sun { new: false, ..one }], to };
        }
        let middle = |radius: f32| {
            let [x, y, z, _] = view.eye;
            let [ahead, ..] = view.rays;
            let level = unit([ahead[0], 0.0, ahead[2]]);
            // Down where it looks, but not further than the ball is large
            let way = add(times(level, 1.0 - ahead[1].abs()), [0.0, ahead[1].min(0.0), 0.0]);
            add([x, y, z], times(way, radius * 0.8))
        };
        let near = reach / 6.0;
        let wanted = middle(reach);
        let good = last.filter(|sun| {
            let off = sub(sun.middle, wanted);
            sun.ways[2] == to && sun.radius == reach * (1.0 + MORE) && dot(off, off).sqrt() < reach * MORE
        });
        let far = match good {
            Some(sun) => Sun { new: false, ..sun },
            None => Sun::new((wanted, reach * (1.0 + MORE)), to, side),
        };
        let near = Sun { edges: Some(view.edges()), ..Sun::new((middle(near), near), to, side) };
        Suns { all: [near, far], to }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Eye;

    #[test]
    fn the_sun_sees_the_upper_thing_first() {
        let to = unit([0.3, 0.8, 0.5]);
        for at in [[0.0; 3], [40.0, 3.0, -900.0]] {
            let matrix = Sun::new((at, 10.0), to, 2048).matrix;
            let (low, high) = (matrix.point(at), matrix.point(add(at, times(to, 30.0))));
            assert!(high[2] < low[2] && high[2] > 0.0 && low[2] < 1.0);
            assert!(low[..2].iter().zip(&high[..2]).all(|(a, b)| (a - b).abs() < 1e-3));
            assert!(low[..2].iter().all(|a| a.abs() < 1e-3));
        }
    }

    #[test]
    fn close_things_are_in_the_fine_picture() {
        let eye = Eye { place: [5.0, 2.0, 5.0], turn: 2.0, tilt: -0.1, angle: 1.0 };
        let [fine, coarse] = Suns::new(&eye.view(1.5), [1.0, 1.0, 0.0], (120.0, 2048), None).all;
        assert!(fine.pixel < coarse.pixel && coarse.new);
        let mut there = eye;
        there.fly(10.0, 0.0, 0.0);
        for sun in [fine, coarse] {
            assert!(sun.matrix.point(there.place)[..2].iter().all(|a| a.abs() < 1.0));
        }
    }

    #[test]
    fn the_coarse_picture_stays_for_a_while() {
        let mut eye = Eye { place: [5.0, 2.0, 5.0], turn: 2.0, tilt: -0.1, angle: 1.0 };
        let suns = |eye: Eye, last| Suns::new(&eye.view(1.5), [1.0, 1.0, 0.0], (120.0, 2048), last).all[1];
        let first = suns(eye, None);
        eye.fly(10.0, 0.0, 0.0);
        let same = suns(eye, Some(first));
        assert!(!same.new && same.matrix == first.matrix);
        eye.fly(10.0, 0.0, 0.0);
        assert!(suns(eye, Some(same)).new);
    }

    #[test]
    fn what_throws_shadows_in() {
        let sun = Sun::new(([0.0; 3], 10.0), unit([1.0, 1.0, 0.0]), 2048);
        assert!(sun.hits([0.0; 3], 1.0) && sun.hits([50.0, 50.0, 0.0], 1.0));
        assert!(!sun.hits([-50.0, -50.0, 0.0], 1.0) && !sun.hits([50.0, 0.0, 0.0], 1.0) && !sun.hits([0.0, 0.0, 12.0], 1.0));
    }
}
