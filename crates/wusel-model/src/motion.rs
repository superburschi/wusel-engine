// SPDX-License-Identifier: GPL-3.0-or-later

//! Bones and what they do: people, animals, doors, machines.
//!
//! A clip here is no curves but a row of finished poses, close enough in time that nobody sees
//! the difference when two of them are mixed. So nothing is to be worked out while playing: the
//! graphics card gets all poses once and is told which one to show.

/// Turns, scales and moves: a matrix whose last row would be 0 0 0 1.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Affine(pub [[f32; 4]; 3]);

impl Default for Affine {
    fn default() -> Affine {
        Affine::ONE
    }
}

impl Affine {
    pub const ONE: Affine = Affine([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);

    /// Only moves.
    pub fn place(to: [f32; 3]) -> Affine {
        let mut all = Affine::ONE;
        (0..3).for_each(|i| all.0[i][3] = to[i]);
        all
    }

    /// Turns by a quaternion (x y z w), which may have any length but 0.
    pub fn turn([x, y, z, w]: [f32; 4]) -> Affine {
        let long = x * x + y * y + z * z + w * w;
        if long <= 0.0 {
            return Affine::ONE;
        }
        let s = 2.0 / long;
        Affine([
            [1.0 - s * (y * y + z * z), s * (x * y - z * w), s * (x * z + y * w), 0.0],
            [s * (x * y + z * w), 1.0 - s * (x * x + z * z), s * (y * z - x * w), 0.0],
            [s * (x * z - y * w), s * (y * z + x * w), 1.0 - s * (x * x + y * y), 0.0],
        ])
    }

    /// `first`, then this one: `a.of(b).point(p)` is `a.point(b.point(p))`.
    pub fn of(&self, first: &Affine) -> Affine {
        let (a, b) = (&self.0, &first.0);
        Affine(std::array::from_fn(|row| {
            std::array::from_fn(|column| {
                let sum: f32 = (0..3).map(|i| a[row][i] * b[i][column]).sum();
                if column == 3 { sum + a[row][3] } else { sum }
            })
        }))
    }

    pub fn point(&self, p: [f32; 3]) -> [f32; 3] {
        self.0.map(|[x, y, z, w]| x * p[0] + y * p[1] + z * p[2] + w)
    }

    /// A direction: not moved.
    pub fn direction(&self, d: [f32; 3]) -> [f32; 3] {
        self.0.map(|[x, y, z, _]| x * d[0] + y * d[1] + z * d[2])
    }

    /// `None` for one that makes everything flat.
    pub fn inverse(&self) -> Option<Affine> {
        let m = &self.0;
        let minor = |r: usize, c: usize| {
            let [(r0, r1), (c0, c1)] = [r, c].map(|i| ((i + 1) % 3, (i + 2) % 3));
            m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0]
        };
        let size: f32 = (0..3).map(|c| m[0][c] * minor(0, c)).sum();
        if size.abs() < 1e-20 {
            return None;
        }
        let mut out = Affine(std::array::from_fn(|r| std::array::from_fn(|c| if c < 3 { minor(c, r) / size } else { 0.0 })));
        let moved = out.direction([m[0][3], m[1][3], m[2][3]]);
        (0..3).for_each(|i| out.0[i][3] = -moved[i]);
        Some(out)
    }

    /// Everything `by` times as large, as a whole: what it moves is moved further.
    pub fn larger(mut self, by: f32) -> Affine {
        self.0.iter_mut().for_each(|row| row[3] *= by);
        self
    }

    /// Part way to another one. Only for two that hardly differ.
    pub fn mixed(&self, other: &Affine, part: f32) -> Affine {
        Affine(std::array::from_fn(|r| std::array::from_fn(|c| self.0[r][c] + (other.0[r][c] - self.0[r][c]) * part)))
    }
}

/// Something that moves and takes the corners along that hang on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bone {
    pub name: String,
    /// Its number in the same row, always a smaller one
    pub parent: Option<usize>,
    /// Where it is while nothing happens, in the parent
    pub rest: Affine,
    /// From the model's places, as the meshes have them, to the bone's own
    pub unbind: Affine,
}

/// What a corner hangs on: numbers of bones, and how much of it on each; together 255.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Hold {
    pub bones: [u8; 4],
    pub parts: [u8; 4],
}

impl Default for Hold {
    fn default() -> Hold {
        Hold { bones: [0; 4], parts: [255, 0, 0, 0] }
    }
}

/// A movement for a row of bones.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip {
    pub name: String,
    pub seconds: f32,
    /// How many
    pub bones: usize,
    /// Where each bone is in the model: all bones of the first pose, then of the next one. The
    /// first is at 0, the last one at the end; at least one
    pub poses: Vec<Affine>,
}

impl Clip {
    /// Of `bones` whose places in their parents `at` tells for a time in seconds; as many poses
    /// as it takes for `rate` a second.
    pub fn new(name: &str, bones: &[Bone], seconds: f32, rate: f32, mut at: impl FnMut(usize, f32) -> Affine) -> Clip {
        let steps = if seconds > 0.0 { (seconds * rate).round().max(1.0) as usize } else { 0 };
        let mut poses: Vec<Affine> = Vec::with_capacity((steps + 1) * bones.len());
        for step in 0..=steps {
            let time = if steps > 0 { seconds * step as f32 / steps as f32 } else { 0.0 };
            let first = poses.len();
            for (i, bone) in bones.iter().enumerate() {
                let own = at(i, time);
                let parent = bone.parent.filter(|p| *p < i);
                poses.push(parent.map_or(own, |p| poses[first + p].of(&own)));
            }
        }
        Clip { name: name.into(), seconds, bones: bones.len(), poses }
    }

    /// The bones as they stand while nothing happens.
    pub fn rest(bones: &[Bone]) -> Clip {
        Clip::new("rest", bones, 0.0, 0.0, |i, _| bones[i].rest)
    }

    /// How many steps there are from the first to the last pose.
    pub fn steps(&self) -> usize {
        (self.poses.len() / self.bones.max(1)).saturating_sub(1)
    }

    pub fn pose(&self, step: usize) -> &[Affine] {
        &self.poses[step * self.bones..][..self.bones]
    }

    /// Where a bone is at a time; before the start and after the end as there.
    pub fn at(&self, bone: usize, seconds: f32) -> Affine {
        let steps = self.steps();
        let step = if steps > 0 { (seconds / self.seconds * steps as f32).clamp(0.0, steps as f32) } else { 0.0 };
        let from = (step as usize).min(steps.saturating_sub(1));
        let to = (from + 1).min(steps);
        self.pose(from)[bone].mixed(&self.pose(to)[bone], step - from as f32)
    }

    /// As [`crate::Model::moved`].
    pub fn moved(&mut self, by: &Affine) {
        self.poses.iter_mut().for_each(|at| *at = by.of(at));
    }

    /// Of some of its bones alone.
    pub fn only(&self, bones: &[usize]) -> Clip {
        let poses = self.poses.chunks_exact(self.bones.max(1)).flat_map(|pose| bones.iter().map(|b| pose[*b])).collect();
        Clip { name: self.name.clone(), seconds: self.seconds, bones: bones.len(), poses }
    }

    /// Leaves `bone` where the meshes have it, whatever the clip says, and all others as far from
    /// it as they were. (Some houses would jump aside for their doors.)
    pub fn seat(&mut self, bones: &[Bone], bone: usize) {
        for pose in self.poses.chunks_exact_mut(bones.len().max(1)) {
            let back = pose[bone].of(&bones[bone].unbind).inverse().unwrap_or_default();
            pose.iter_mut().for_each(|at| *at = back.of(at));
        }
    }
}

impl crate::Model {
    /// The number of the bone with this name, whatever the case of its letters.
    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name.eq_ignore_ascii_case(name))
    }

    /// Everything larger, bones too. (Clips are to be made for the larger bones.)
    pub fn scale(&mut self, by: f32) {
        self.meshes.iter_mut().flat_map(|m| &mut m.vertices).for_each(|v| v.place = v.place.map(|x| x * by));
        for bone in &mut self.bones {
            [bone.rest, bone.unbind] = [bone.rest, bone.unbind].map(|a| a.larger(by));
        }
    }

    /// All of it turned or put elsewhere. (Its clips have to be, too: [`Clip::moved`].) `by` must not
    /// make anything flat, larger or slanted.
    pub fn moved(&mut self, by: &Affine) {
        for vertex in self.meshes.iter_mut().flat_map(|m| &mut m.vertices) {
            (vertex.place, vertex.normal) = (by.point(vertex.place), by.direction(vertex.normal));
        }
        let back = by.inverse().unwrap_or_default();
        for bone in &mut self.bones {
            if bone.parent.is_none() {
                bone.rest = by.of(&bone.rest);
            }
            bone.unbind = bone.unbind.of(&back);
        }
    }

    /// How far a clip moves what hangs on each bone away from where the meshes have it.
    pub fn far(&self, clip: &Clip) -> Vec<f32> {
        let mut far = vec![0.0f32; self.bones.len()];
        // (each place once: corners share them)
        let mut places: Vec<Vec<[f32; 3]>> = vec![Vec::new(); self.bones.len()];
        for (vertex, hold) in self.meshes.iter().flat_map(|m| m.vertices.iter().zip(&m.skin)) {
            for (bone, _) in hold.bones.iter().zip(hold.parts).filter(|h| h.1 > 0) {
                places[usize::from(*bone)].push(vertex.place);
            }
        }
        for places in &mut places {
            places.sort_unstable_by_key(|p| p.map(f32::to_bits));
            places.dedup();
        }
        for step in 0..=clip.steps() {
            for (((bone, at), far), places) in self.bones.iter().zip(clip.pose(step)).zip(&mut far).zip(&places) {
                let skin = at.of(&bone.unbind);
                *far = places.iter().fold(*far, |far, place| {
                    let to = skin.point(*place);
                    let [x, y, z] = [0, 1, 2].map(|i| to[i] - place[i]);
                    far.max(x * x + y * y + z * z)
                });
            }
        }
        far.into_iter().map(f32::sqrt).collect()
    }

    /// Lets everything hang on one bone, which need not be one of its own.
    pub fn hang(&mut self, bone: u8) {
        let hold = Hold { bones: [bone, 0, 0, 0], parts: [255, 0, 0, 0] };
        self.meshes.iter_mut().for_each(|m| m.skin = vec![hold; m.vertices.len()]);
    }

    /// What hangs on nothing hangs on the first bone from now on: so all of it can be moved.
    pub fn stiff(&mut self) {
        let hold = Hold { bones: [0; 4], parts: [255, 0, 0, 0] };
        self.meshes.iter_mut().filter(|m| m.skin.is_empty()).for_each(|m| m.skin = vec![hold; m.vertices.len()]);
    }

    /// The places of a mesh's corners while its bones are as in `pose`.
    pub fn posed(&self, mesh: usize, pose: &[Affine]) -> Vec<[f32; 3]> {
        let mesh = &self.meshes[mesh];
        let skin: Vec<Affine> = self.bones.iter().zip(pose).map(|(b, at)| at.of(&b.unbind)).collect();
        let moved = |(vertex, hold): (&crate::Vertex, &Hold)| {
            let mut place = [0.0; 3];
            for (bone, part) in hold.bones.iter().zip(hold.parts).filter(|h| h.1 > 0) {
                let at = skin[*bone as usize].point(vertex.place);
                (0..3).for_each(|i| place[i] += at[i] * f32::from(part) / 255.0);
            }
            place
        };
        if mesh.skin.is_empty() {
            return mesh.vertices.iter().map(|v| v.place).collect();
        }
        mesh.vertices.iter().zip(&mesh.skin).map(moved).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    }

    #[test]
    fn there_and_back() {
        let quarter = Affine::turn([0.0, 0.5f32.sqrt(), 0.0, 0.5f32.sqrt()]);
        assert!(near(quarter.point([0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]));
        let both = Affine::place([1.0, 2.0, 3.0]).of(&quarter);
        assert!(near(both.point([0.0, 0.0, 1.0]), [2.0, 2.0, 3.0]));
        let back = both.inverse().unwrap();
        assert!(near(back.point(both.point([5.0, -4.0, 0.5])), [5.0, -4.0, 0.5]));
        assert_eq!(Affine([[0.0; 4]; 3]).inverse(), None);
    }

    #[test]
    fn a_hand_goes_with_its_arm() {
        let bone = |parent, x| Bone { parent, rest: Affine::place([x, 0.0, 0.0]), ..Bone::default() };
        let bones = [bone(None, 1.0), bone(Some(0), 2.0)];
        // Half a turn of the arm about the vertical in a second
        let clip = Clip::new("wave", &bones, 1.0, 24.0, |i, t| match i {
            0 => bones[0].rest.of(&Affine::turn([0.0, (t * 1.570_796_4).sin(), 0.0, (t * 1.570_796_4).cos()])),
            _ => bones[1].rest,
        });
        assert_eq!((clip.steps(), clip.poses.len()), (24, 50));
        assert!(near(clip.at(1, 0.0).point([0.0; 3]), [3.0, 0.0, 0.0]));
        assert!(near(clip.at(1, 0.5).point([0.0; 3]), [1.0, 0.0, -2.0]));
        assert!(near(clip.at(1, 9.0).point([0.0; 3]), [-1.0, 0.0, 0.0]));
        // Between two poses
        let [x, _, z] = clip.at(1, 0.51).point([0.0; 3]);
        assert!(((x - 1.0).hypot(z) - 2.0).abs() < 0.005);
        assert_eq!(Clip::rest(&bones).at(1, 3.0), Affine::place([3.0, 0.0, 0.0]));
        // Held at the shoulder
        let mut held = clip.clone();
        held.poses.iter_mut().for_each(|at| *at = Affine::place([0.0, 7.0, 0.0]).of(at));
        held.seat(&bones, 0);
        assert!(near(held.at(0, 0.5).point([0.0; 3]), [0.0; 3]));
        assert!(near(held.at(1, 0.5).point([0.0; 3]), [2.0, 0.0, 0.0]));
    }
}
