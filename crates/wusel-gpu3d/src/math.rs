// SPDX-License-Identifier: GPL-3.0-or-later

//! The little geometry that is needed.

pub type Vec3 = [f32; 3];

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] + b[i])
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}

pub fn times(a: Vec3, by: f32) -> Vec3 {
    a.map(|a| a * by)
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The same direction with length 1; up for a vector without a length.
pub fn unit(a: Vec3) -> Vec3 {
    let length = dot(a, a).sqrt();
    if length > 0.0 { times(a, 1.0 / length) } else { [0.0, 1.0, 0.0] }
}

/// Column by column, as shaders have it: `m.0[3]` is where the middle goes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Matrix(pub [[f32; 4]; 4]);

impl Matrix {
    pub const ONE: Matrix = Matrix([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);

    /// To a place, turned (what looks south looks west after a quarter) and with a size.
    pub fn place(at: Vec3, turn: f32, size: f32) -> Matrix {
        let (sin, cos) = turn.sin_cos();
        let (sin, cos) = (sin * size, cos * size);
        Matrix([
            [cos, 0.0, sin, 0.0],
            [0.0, size, 0.0, 0.0],
            [-sin, 0.0, cos, 0.0],
            [at[0], at[1], at[2], 1.0],
        ])
    }

    pub fn point(&self, p: Vec3) -> [f32; 4] {
        let m = &self.0;
        std::array::from_fn(|i| m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2] + m[3][i])
    }
}

impl std::ops::Mul for Matrix {
    type Output = Matrix;

    /// First `other`, then `self`.
    fn mul(self, other: Matrix) -> Matrix {
        let column = |c: [f32; 4]| {
            std::array::from_fn(|i| (0..4).map(|k| self.0[k][i] * c[k]).sum())
        };
        Matrix(other.0.map(column))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_clockwise_seen_from_above() {
        let quarter = std::f32::consts::FRAC_PI_2;
        let m = Matrix::place([10.0, 1.0, 0.0], quarter, 2.0);
        // One south becomes two west
        let [x, y, z, w] = m.point([0.0, 0.0, 1.0]);
        assert!((x - 8.0).abs() < 1e-5 && z.abs() < 1e-5, "{x} {z}");
        assert_eq!((y, w), (1.0, 1.0));
    }

    #[test]
    fn one_after_the_other() {
        let a = Matrix::place([1.0, 2.0, 3.0], 0.3, 1.5);
        let b = Matrix::place([-4.0, 0.0, 1.0], 1.3, 0.5);
        let p = [0.2, 0.4, -0.8];
        let [x, y, z, _] = b.point(p);
        let (one, two) = (a.point([x, y, z]), (a * b).point(p));
        assert!(one.iter().zip(two).all(|(a, b)| (a - b).abs() < 1e-5));
        assert_eq!(a * Matrix::ONE, a);
    }
}
