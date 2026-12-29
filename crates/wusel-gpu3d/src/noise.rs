// SPDX-License-Identifier: GPL-3.0-or-later

//! Soft hills by chance, which make patches, waves, clouds and ragged borders. A shader could make
//! them up for every pixel; to look them up in a picture is many times as fast.

use wgpu::util::DeviceExt;
use wusel_gpu::gpu::Gpu;

/// Hills in a row until they begin again, and dots for one of them (as in `common.wgsl`).
const HILLS: i32 = 64;
const DOTS: i32 = 16;

/// Always the same number from 0 to 1 for a place.
fn chance(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    ((n ^ (n >> 15)) & 0xffff) as f32 / 65535.0
}

/// How high it is there, from 0 to 1, and how it rises to the right and down.
fn hills(x: f32, y: f32) -> [f32; 3] {
    let (i, k) = (x.floor(), y.floor());
    let soft = |t: f32| (t * t * t * (t * (t * 6.0 - 15.0) + 10.0), 30.0 * t * t * (t * (t - 2.0) + 1.0));
    let ((u, du), (v, dv)) = (soft(x - i), soft(y - k));
    let at = |a: i32, b: i32| chance((i as i32 + a).rem_euclid(HILLS), (k as i32 + b).rem_euclid(HILLS));
    let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
    let both = a - b - c + d;
    [a + (b - a) * u + (c - a) * v + both * u * v, du * (b - a + both * v), dv * (c - a + both * u)]
}

pub(crate) fn picture(gpu: &Gpu) -> wgpu::TextureView {
    let mut side = HILLS * DOTS;
    let place = |n: i32| (n as f32 + 0.5) / DOTS as f32;
    let all = (0..side).flat_map(|y| (0..side).map(move |x| (x, y)));
    let mut dots: Vec<[f32; 3]> = all
        .map(|(x, y)| {
            let [height, right, down] = hills(place(x), place(y));
            [height, right / 4.0 + 0.5, down / 4.0 + 0.5]
        })
        .collect();
    let mut bytes = Vec::new();
    let levels = side.ilog2() + 1;
    for level in 0..levels {
        if level > 0 {
            let (wide, half) = (side as usize, side as usize / 2);
            let four = |i: usize| {
                let at = i / half * 2 * wide + i % half * 2;
                let of = [at, at + 1, at + wide, at + wide + 1];
                [0, 1, 2].map(|k| of.iter().map(|n| dots[*n][k]).sum::<f32>() / 4.0)
            };
            dots = (0..half * half).map(four).collect();
            side /= 2;
        }
        for dot in &dots {
            let [r, g, b] = dot.map(|n| (n.clamp(0.0, 1.0) * 1023.0).round() as u32);
            bytes.extend((r | g << 10 | b << 20).to_le_bytes());
        }
    }
    let side = (HILLS * DOTS) as u32;
    let what = wgpu::TextureDescriptor {
        label: Some("3d noise"),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgb10a2Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    };
    let order = wgpu::util::TextureDataOrder::LayerMajor;
    gpu.device.create_texture_with_data(&gpu.queue, &what, order, &bytes).create_view(&Default::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hills_begin_again() {
        let end = HILLS as f32;
        for (x, y) in [(0.0, 0.3), (3.7, 9.2), (63.9, 63.5)] {
            let (here, there) = (hills(x, y), hills(x + end, y - end));
            assert!((0..3).all(|i| (here[i] - there[i]).abs() < 1e-3));
            assert!((0.0..=1.0).contains(&here[0]));
            // They rise as they say
            let right = (hills(x + 0.01, y)[0] - hills(x - 0.01, y)[0]) / 0.02;
            assert!((right - here[1]).abs() < 0.05, "{right} {here:?}");
        }
    }
}
