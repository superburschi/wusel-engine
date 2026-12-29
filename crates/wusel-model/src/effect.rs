// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke, fire, dust, sparks: many small pictures that come from one place, live for a while and
//! are gone. Nothing is kept about them: where the one with number n is at a time can be worked
//! out from the time and n alone, so the graphics card does all of it.

/// Between the lowest and the highest: a middle, and how far from there to both sides.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spread<T> {
    pub middle: T,
    pub off: T,
}

/// Something over the life of one of them, from 0 to 1: `a + b t + c t² + d t³`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve(pub [f32; 4]);

impl Curve {
    pub const ONE: Curve = Curve([1.0, 0.0, 0.0, 0.0]);

    /// In a straight line.
    pub fn line(from: f32, to: f32) -> Curve {
        Curve([from, to - from, 0.0, 0.0])
    }

    /// Begins and ends slowly.
    pub fn eased(from: f32, to: f32) -> Curve {
        Curve([from, 0.0, 3.0 * (to - from), -2.0 * (to - from)])
    }

    pub fn at(&self, t: f32) -> f32 {
        let [a, b, c, d] = self.0;
        a + t * (b + t * (c + t * d))
    }
}

/// How one of them is lit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lit {
    /// The same everywhere
    #[default]
    Flat,
    /// As a ball
    Ball,
    /// As a part of the whole cloud
    Cloud,
    /// It is light itself, which is added to what is behind it
    Glow,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    pub name: String,
    /// So many at the same time
    pub many: u32,
    /// Everyone lives only once, so it ends by itself
    pub once: bool,
    /// Where they begin, from the effect's own place
    pub place: Spread<[f32; 3]>,
    /// Units a second
    pub speed: Spread<[f32; 3]>,
    /// Side of the picture
    pub size: Spread<f32>,
    /// Seconds one lives
    pub life: Spread<f32>,
    /// Seconds from one to the next
    pub gap: Spread<f32>,
    pub colour: Spread<[f32; 4]>,
    /// What part of the picture is shown: left, upper, right and lower edge from 0 to 1
    pub picture: [f32; 4],
    /// So many pictures beside each other from there on are shown during a life
    pub frames: u32,
    /// What its numbers are multiplied by during a life. The way so far is speed times this times age
    pub faster: Curve,
    pub larger: Curve,
    pub brighter: Curve,
    pub denser: Curve,
    pub lit: Lit,
    /// Lies on the ground or on water instead of looking at the viewer
    pub lies: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves() {
        assert_eq!([0.0, 0.5, 1.0].map(|t| Curve::line(1.0, 3.0).at(t)), [1.0, 2.0, 3.0]);
        assert_eq!([0.0, 0.5, 1.0].map(|t| Curve::eased(1.0, 3.0).at(t)), [1.0, 2.0, 3.0]);
        assert!(Curve::eased(0.0, 1.0).at(0.1) < 0.05);
    }
}
