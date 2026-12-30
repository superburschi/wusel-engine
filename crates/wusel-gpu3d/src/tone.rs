// SPDX-License-Identifier: GPL-3.0-or-later

//! Light as colours of the screen. A pixel of the window looks up its colour in a cube that knows a few
//! of them, because working it out would take a slow card longer than drawing half of the land.

use wusel_gpu::Gpu;

/// Colours along a side of the cube.
const SIDE: usize = 48;
/// As in `common.wgsl`: the picture knows the root of the light, as a part of this.
const MOST_LIGHT: f32 = 2.5;

/// What the screen shows for light: as it is, only what is too bright is pressed together. `vivid`: how
/// much stronger than that the colours are.
fn screen(light: [f32; 3], vivid: f32) -> [f32; 3] {
    const FROM: f32 = 0.8;
    let most = light[0].max(light[1]).max(light[2]);
    let mut colour = light;
    if most > FROM {
        let pressed = 1.0 - (1.0 - FROM) * (1.0 - FROM) / (most + 1.0 - 2.0 * FROM);
        // And what is far too bright loses its colour
        let white = 1.0 - 1.0 / (0.15 * (most - pressed) + 1.0);
        colour = colour.map(|c| c * pressed / most * (1.0 - white) + pressed * white);
    }
    // As painted: darker shade, brighter light, stronger colours
    let strong = colour.map(|c| {
        let real = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
        real + (real * real * (3.0 - 2.0 * real) - real) * 0.6 * vivid
    });
    let grey = strong[0] * 0.3 + strong[1] * 0.6 + strong[2] * 0.1;
    strong.map(|c| (grey + (c - grey) * (1.0 + 0.1 * vivid)).clamp(0.0, 1.0))
}

/// What the screen shows for each colour of a picture, red first and blue last.
fn colours(vivid: f32) -> Vec<u8> {
    let light = |i: usize| (i as f32 / (SIDE - 1) as f32).powi(2) * MOST_LIGHT;
    let mut all = Vec::with_capacity(SIDE * SIDE * SIDE * 4);
    for i in 0..SIDE * SIDE * SIDE {
        let colour = screen([i % SIDE, i / SIDE % SIDE, i / SIDE / SIDE].map(light), vivid);
        all.extend(colour.map(|c| (c * 255.0).round() as u8));
        all.push(255);
    }
    all
}

/// The cube for a target of this format. If that makes screen colours of what it gets, the cube undoes it.
pub fn cube(gpu: &Gpu, vivid: f32, target: wgpu::TextureFormat) -> wgpu::TextureView {
    let side = SIDE as u32;
    let size = wgpu::Extent3d { width: side, height: side, depth_or_array_layers: side };
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("3d tone"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: if target.is_srgb() { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let rows = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * side), rows_per_image: Some(side) };
    gpu.queue.write_texture(texture.as_image_copy(), &colours(vivid), rows, size);
    texture.create_view(&Default::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the card looks it up, for a target that makes screen colours itself (`linear`) and one that does not.
    fn found(all: &[u8], kept: [f32; 3], linear: bool) -> [f32; 3] {
        let at = kept.map(|k| k * (SIDE - 1) as f32);
        let low = at.map(|a| (a as usize).min(SIDE - 2));
        let there = |c: f32| if linear { if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } } else { c };
        let back = |c: f32| if linear { if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 } } else { c };
        std::array::from_fn(|channel| {
            let sum = (0..8).map(|corner| {
                let on = [corner & 1, corner >> 1 & 1, corner >> 2];
                let part: f32 = (0..3).map(|i| {
                    let after = at[i] - low[i] as f32;
                    if on[i] == 1 { after } else { 1.0 - after }
                }).product();
                let [r, g, b] = [0, 1, 2].map(|i| low[i] + on[i]);
                part * there(f32::from(all[((b * SIDE + g) * SIDE + r) * 4 + channel]) / 255.0)
            }).sum();
            back(sum)
        })
    }

    /// Nobody can see that a colour was looked up.
    #[test]
    fn the_cube_knows_every_colour() {
        for vivid in [0.0, 1.0] {
            let all = colours(vivid);
            for linear in [false, true] {
                let (mut worst, mut sum, mut count) = ((0.0, [0.0; 3]), 0.0, 0);
                for i in 0..61 * 61 * 61 {
                    let kept = [i % 61, i / 61 % 61, i / 61 / 61].map(|k| k as f32 / 60.0);
                    let real = screen(kept.map(|k| k * k * MOST_LIGHT), vivid);
                    let off = found(&all, kept, linear).iter().zip(real).map(|(a, b)| (a - b).abs() * 255.0).fold(0.0, f32::max);
                    if off > worst.0 {
                        worst = (off, kept);
                    }
                    (sum, count) = (sum + off, count + 1);
                }
                let middle = sum / count as f32;
                println!("vivid {vivid}, linear {linear}: {middle:.2} of 255 off, at most {:.2} for {:?}", worst.0, worst.1);
                assert!(middle < 0.5 && worst.0 < 5.0, "{middle} {worst:?}");
            }
        }
    }
}
