// SPDX-License-Identifier: GPL-3.0-or-later

//! What is where on the picture of a match: under the mouse, and where to draw something that belongs
//! to a node.

use wusel_gpu3d::land::{Round, rounds};
use wusel_gpu3d::{Place, View};

use crate::view::Played;
use crate::{Ground, wild};

/// A node, as the scene counts them.
pub type Node = (u16, u16);

/// What is under a place of the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Under {
    /// The node closest to where the ground is seen, or would be if nothing stood there
    pub node: Option<Node>,
    /// The house in front of it
    pub house: Option<Node>,
}

/// Where a node is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// In pixels from the upper left corner
    pub at: [f32; 2],
    /// Pixels for one of the old pictures there: with that they are as large as what stands around
    pub zoom: f32,
    /// Is there a hill in front of it?
    pub hidden: bool,
}

/// A match as one sees it with a camera.
pub struct Sight<'a> {
    played: &'a Played,
    view: &'a View,
    size: [f32; 2],
    /// Everywhere the map is seen
    rounds: Vec<Round>,
    /// The highest there is
    top: f32,
    /// Pixels for one of the old pictures, one unit ahead
    zoom: f32,
}

impl<'a> Sight<'a> {
    /// `size` of the picture in pixels.
    pub fn new(played: &'a Played, view: &'a View, size: [f32; 2]) -> Sight<'a> {
        let shape = &played.second.shape;
        let ([x, _, z], far) = view.reach(wild::LIGHT.fades[1]);
        // (a hill is a little higher than its nodes, and a house stands beside its node)
        let top = played.second.levels().iter().fold(f32::MIN, |top, level| top.max(*level)) + shape.field / 2.0;
        let rounds = rounds(shape, [x, z], far + 4.0 * shape.field);
        Sight { played, view, size, rounds, top, zoom: shape.field / played.pixels()[0] / view.pixel(size[1]) }
    }

    /// What is under a place, in pixels from the upper left corner.
    pub fn under(&self, [x, y]: [f32; 2]) -> Under {
        let [from, way] = self.view.ray([x / self.size[0], y / self.size[1]]);
        let (second, stage) = (&self.played.second, &self.played.stage);
        // (without perspective the picture begins far away)
        let far = if self.view.eye[3] == 0.0 { f32::MAX } else { wild::LIGHT.fades[1] };
        let ground = Ground(self.played.show.terrain.land()).hit(from, way, self.top, far);
        let node = ground.map(|t| second.nearest([from[0] + way[0] * t, from[2] + way[2] * t]));
        let mut nearest = ground.unwrap_or(far);
        let mut house = None;
        for (node, place, ends) in second.boxes(&stage.stock) {
            for round in &self.rounds {
                let mut place = place;
                (place.at[0], place.at[2]) = (place.at[0] + round.moved[0], place.at[2] + round.moved[1]);
                if let Some(t) = through(&place, ends, from, way).filter(|t| *t < nearest) {
                    (nearest, house) = (t, Some(node));
                }
            }
        }
        Under { node, house }
    }

    /// Everywhere a node is on the picture: more than once if one sees around the world.
    pub fn spots(&self, (x, y): Node) -> impl Iterator<Item = Spot> {
        let second = &self.played.second;
        let node = second.node(x, y);
        let ([x, z], level) = (second.shape.place(node), second.levels()[second.shape.index(node)]);
        self.rounds.iter().filter_map(move |round| {
            let place = [x + round.moved[0], level, z + round.moved[1]];
            let ([x, y], ahead) = self.view.on(place)?;
            let inside = |n: f32| (-0.1..=1.1).contains(&n);
            (inside(x) && inside(y)).then(|| Spot {
                at: [x * self.size[0], y * self.size[1]],
                zoom: self.zoom / ahead,
                hidden: self.hidden(place),
            })
        })
    }

    /// Is there a hill between a place and the eye?
    fn hidden(&self, [x, y, z]: [f32; 3]) -> bool {
        /// So many steps of half a field it is looked for
        const FAR: usize = 64;
        let second = &self.played.second;
        let [ex, ey, ez, one] = self.view.eye;
        // (to the eye, or towards it)
        let way = [ex - x * one, ey - y * one, ez - z * one];
        let aside = way[0].hypot(way[2]).max(1e-6);
        let step = second.shape.field / 2.0 / aside;
        let last = if one == 0.0 { f32::MAX } else { 1.0 };
        (1..FAR).map(|i| i as f32 * step).take_while(|t| *t < last && y + way[1] * t < self.top).any(|t| {
            let ground = second.level([x + way[0] * t, z + way[2] * t]);
            ground > y + way[1] * t + second.shape.field / 32.0
        })
    }
}

/// How far along a ray one comes to a box that belongs to something that stands there.
fn through(place: &Place, [low, high]: [[f32; 3]; 2], from: [f32; 3], way: [f32; 3]) -> Option<f32> {
    let (from, way) = (place.under(from), place.within(way));
    let (mut enters, mut leaves) = (0.0f32, f32::MAX);
    for i in 0..3 {
        if way[i].abs() < 1e-9 {
            if !(low[i]..=high[i]).contains(&from[i]) {
                return None;
            }
            continue;
        }
        let [a, b] = [low[i], high[i]].map(|end| (end - from[i]) / way[i]);
        (enters, leaves) = (enters.max(a.min(b)), leaves.min(a.max(b)));
    }
    (enters < leaves).then_some(enters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_hits_a_box_where_it_stands() {
        // Two wide, four high, and one deep; turned by a quarter and twice as large
        let place = Place::new([10.0, 1.0, 5.0], std::f32::consts::FRAC_PI_2, 2.0);
        let ends = [[-1.0, 0.0, -0.5], [1.0, 4.0, 0.5]];
        let hit = |from, way| through(&place, ends, from, way);
        let east = |z| hit([0.0, 2.0, z], [1.0, 0.0, 0.0]);
        assert!((east(5.0).expect("the middle") - 9.0).abs() < 1e-4);
        assert!(east(6.9).is_some() && east(7.1).is_none());
        let south = |x| hit([x, 2.0, 0.0], [0.0, 0.0, 1.0]);
        assert!((south(10.0).expect("the middle") - 3.0).abs() < 1e-4);
        assert!(south(10.9).is_some() && south(11.1).is_none());
        assert!(hit([10.0, 20.0, 5.0], [0.0, -1.0, 0.0]).is_some_and(|t| (t - 11.0).abs() < 1e-4));
        // Behind one's back
        assert_eq!(hit([20.0, 2.0, 5.0], [1.0, 0.0, 0.0]), None);
    }
}
