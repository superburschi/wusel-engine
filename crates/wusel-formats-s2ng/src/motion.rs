// SPDX-License-Identifier: GPL-3.0-or-later

//! What the bones of the game's models do: walking, chopping, doors, mills.
//!
//! A clip file has a track for each bone that moves, and a track has three curves: place, turn
//! and stretch. They are B-splines of degree 0, 1 or 2 over uneven times.

use wusel_model::{Affine, Bone, Clip};

use crate::granny::{File, Object};
use crate::model::{self, Axes};
use crate::{Data, Error, Model, Result};

/// Numbers over time, `N` at once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve<const N: usize> {
    /// 0: jumps, 1: straight from knot to knot, 2: round
    pub degree: usize,
    /// Seconds, never falling
    pub knots: Vec<f32>,
    pub controls: Vec<[f32; N]>,
}

impl<const N: usize> Curve<N> {
    fn parse(track: &Object, name: &str) -> Result<Curve<N>> {
        let wrong = Error::Damaged("wrong curve");
        let Some(curve) = track.object(name) else { return Ok(Curve::default()) };
        let row = |name| -> Vec<f32> {
            let row = curve.row(name);
            let numbers = row.and_then(|r| r.numbers::<1>(&r.fields.first()?.name.clone()));
            numbers.unwrap_or_default().into_iter().flatten().collect()
        };
        let (degree, knots, controls) = (curve.integer("Degree"), row("Knots"), row("Controls"));
        let degree = degree.and_then(|d| usize::try_from(d).ok()).filter(|d| *d <= 2).ok_or(wrong)?;
        let wrong = Error::Damaged("wrong curve");
        if controls.len() != knots.len() * N || knots.is_sorted() != true {
            return Err(wrong);
        }
        let controls = controls.chunks_exact(N).map(|c| std::array::from_fn(|i| c[i])).collect();
        Ok(Curve { degree, knots, controls })
    }

    /// The numbers at a time; `None` without any. With `round` the end goes on at the start.
    /// Controls are taken as they are, or `like` turns each into one that fits the one before.
    fn at(&self, t: f32, round: bool, like: impl Fn([f32; N], [f32; N]) -> [f32; N]) -> Option<[f32; N]> {
        let (knots, controls) = (&self.knots, &self.controls);
        let count = knots.len() as i64;
        let last = *knots.last()?;
        let degree = self.degree;
        let k = (knots.partition_point(|x| *x < t) as i64).max(1);
        // Which control, and when
        let find = |i: i64| -> (f32, [f32; N]) {
            let turns = round && count > 1;
            let (i, later) = match i {
                i if i < 0 && turns => (i + count - 1, -last),
                i if i >= count - 1 && turns => (i - (count - 1), last),
                i => (i.clamp(0, count - 1), 0.0),
            };
            let i = i.clamp(0, count - 1) as usize;
            (knots[i] + later, controls[i])
        };
        if degree == 0 || count == 1 {
            return Some(find(k.min(count - 1)).1);
        }
        let first = k - degree as i64;
        let mut near: [(f32, [f32; N]); 4] = std::array::from_fn(|i| find(first + i as i64));
        for i in 1..=degree {
            near[i].1 = like(near[i - 1].1, near[i].1);
        }
        let part = |from: f32, to: f32| if to > from { (t - from) / (to - from) } else { 1.0 };
        Some(match degree {
            1 => {
                let [(t0, a), (t1, b), ..] = near;
                let x = part(t0, t1).clamp(0.0, 1.0);
                std::array::from_fn(|i| a[i] + (b[i] - a[i]) * x)
            }
            _ => {
                let [(t0, p0), (t1, p1), (t2, p2), (t3, _)] = near;
                let (a, b) = (part(t1, t2), part(t0, t2));
                let c = a + b - a * b;
                let e = a * part(t1, t3);
                std::array::from_fn(|i| e * p2[i] + (c - e) * p1[i] + (1.0 - c) * p0[i])
            }
        })
    }
}

/// How a bone moves in its parent.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub bone: String,
    pub place: Curve<3>,
    pub turn: Curve<4>,
    pub stretch: Curve<9>,
}

impl Track {
    /// In the file's axes.
    fn at(&self, t: f32, round: bool) -> Affine {
        let as_is = |_: [f32; 3], next| next;
        let place = self.place.at(t, round, as_is).unwrap_or_default();
        let turn = self.turn.at(t, round, |last: [f32; 4], next| {
            let same: f32 = last.iter().zip(next).map(|(a, b)| a * b).sum();
            if same < 0.0 { next.map(|x| -x) } else { next }
        });
        let stretch = self.stretch.at(t, round, |_, next| next);
        model::affine(place, turn.unwrap_or([0.0, 0.0, 0.0, 1.0]), stretch.unwrap_or(model::NO_STRETCH))
    }
}

/// A movement in a file.
#[derive(Clone, Debug, Default)]
pub struct Motion {
    pub name: String,
    pub seconds: f32,
    /// From one of the pictures it was made from to the next
    pub step: f32,
    /// By the name of the model they are for
    pub groups: Vec<(String, Vec<Track>)>,
    axes: Axes,
}

impl Motion {
    /// All movements of a file; nearly every file has one.
    pub fn parse(file: &[u8]) -> Result<Vec<Motion>> {
        let file = File::parse(file)?;
        let root = file.root();
        root.fields()?;
        let axes = model::axes(root.object("ArtToolInfo"));
        let motion = |a: &Object| -> Result<Motion> {
            let track = |t: &Object| -> Result<Track> {
                Ok(Track {
                    bone: t.text("Name").unwrap_or_default(),
                    place: Curve::parse(t, "PositionCurve")?,
                    turn: Curve::parse(t, "OrientationCurve")?,
                    stretch: Curve::parse(t, "ScaleShearCurve")?,
                })
            };
            let group = |g: &Object| -> Result<(String, Vec<Track>)> {
                let tracks = g.objects("TransformTracks").iter().map(track).collect::<Result<_>>()?;
                Ok((g.text("Name").unwrap_or_default(), tracks))
            };
            Ok(Motion {
                name: a.text("Name").unwrap_or_default(),
                seconds: a.number("Duration").filter(|s| (0.0..3600.0).contains(s)).ok_or(Error::Damaged("wrong time"))?,
                step: a.number("TimeStep").unwrap_or_default(),
                groups: a.objects("TrackGroups").iter().map(group).collect::<Result<_>>()?,
                axes,
            })
        };
        root.objects("Animations").iter().map(motion).collect()
    }

    /// The poses of these bones, `rate` a second. With `round` it is played again and again.
    pub fn clip(&self, bones: &[Bone], size: f32, rate: f32, round: bool) -> Clip {
        let tracks: Vec<Option<&Track>> = bones.iter().map(|b| self.track(bones, &b.name)).collect();
        Clip::new(&self.name, bones, self.seconds, rate, |i, t| match tracks[i] {
            Some(track) => model::turned_over(&self.axes, &track.at(t, round)).larger(size),
            None => bones[i].rest,
        })
    }

    /// Some files have a second group for something else that stands on the same place.
    fn track(&self, bones: &[Bone], name: &str) -> Option<&Track> {
        let fits = |tracks: &[Track]| tracks.iter().filter(|t| bones.iter().any(|b| b.name == t.bone)).count();
        let (_, tracks) = self.groups.iter().rev().max_by_key(|(_, tracks)| fits(tracks))?;
        tracks.iter().find(|t| t.bone == name)
    }
}

impl Data {
    /// The bones of a model's file.
    pub fn bones(&self, name: &str) -> Result<Vec<Bone>> {
        Ok(Model::parse(&self.read(name)?)?.bones())
    }

    /// The first movement in a file, for bones that are `size` times as large as in their file.
    pub fn clip(&self, name: &str, bones: &[Bone], size: f32, rate: f32, round: bool) -> Result<Clip> {
        let motions = Motion::parse(&self.read(name)?)?;
        let motion = motions.first().ok_or(Error::Damaged("no movement in it"))?;
        Ok(motion.clip(bones, size, rate, round))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve(degree: usize, knots: &[f32], controls: &[f32]) -> Curve<1> {
        Curve { degree, knots: knots.to_vec(), controls: controls.iter().map(|c| [*c]).collect() }
    }

    fn at(curve: &Curve<1>, t: f32, round: bool) -> f32 {
        curve.at(t, round, |_, next| next).unwrap()[0]
    }

    #[test]
    fn straight_and_constant() {
        assert_eq!(Curve::<3>::default().at(1.0, true, |_, n| n), None);
        assert_eq!(at(&curve(0, &[0.0], &[7.0]), 3.0, false), 7.0);
        assert_eq!(at(&curve(2, &[0.0], &[7.0]), 3.0, true), 7.0);
        let line = curve(1, &[0.0, 1.0, 3.0], &[0.0, 2.0, 6.0]);
        assert_eq!([0.0, 0.5, 1.0, 2.0, 3.0, 4.0].map(|t| at(&line, t, false)), [0.0, 1.0, 2.0, 4.0, 6.0, 6.0]);
    }

    #[test]
    fn a_round_one_has_no_seam() {
        let wheel = curve(2, &[0.0, 0.25, 0.5, 0.75, 1.0], &[1.0, 0.0, -1.0, 0.0, 1.0]);
        assert!((at(&wheel, 0.0001, true) - at(&wheel, 0.9999, true)).abs() < 0.01);
        // Never further than its controls
        assert!((0..100).all(|i| at(&wheel, i as f32 / 100.0, true).abs() <= 1.0));
    }
}
