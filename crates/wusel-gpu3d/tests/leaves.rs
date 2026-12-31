// SPDX-License-Identifier: GPL-3.0-or-later

//! What the shaders make of leaves, on whatever card there is: DirectX and Vulkan don't tell them
//! the same about a pixel. Needs no game.

use wusel_gpu::gpu::Gpu;
use wusel_gpu::shot::pixels;
use wusel_gpu3d::{Eye, Light, Maps, Mesh, Place, Renderer, Thing, World};
use wusel_model::{Alpha, Material, Vertex};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const SIZE: (u32, u32) = (64, 64);
const LIGHT: Light = Light {
    to: [0.0, 0.6, 0.8],
    sun: [0.8; 3],
    sky: [0.4; 3],
    ground: [0.2; 3],
    haze: [0.0, 0.0, 1.0],
    fades: [1000.0, 2000.0],
    reach: 50.0,
    clouds: 0.0,
    vivid: 0.0,
};

/// The middle of a picture with a green leaf so far away that fills it, if leaves vanish that are closer than half of
/// `clear`.
fn leaf(gpu: &Gpu, away: f32, clear: f32) -> [u8; 4] {
    let mut renderer = Renderer::new(gpu, FORMAT);
    let corner = |[x, y]: [f32; 2]| Vertex { place: [x * away, y * away, 0.0], normal: [0.0, 0.0, 1.0], ..Vertex::default() };
    let mesh = Mesh::new(gpu, &[[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(corner), &[0, 1, 2, 0, 2, 3]);
    let green = Material { colour: [0.1, 0.8, 0.1, 1.0], alpha: Alpha::Cut(0.5), through: 0.5, ..Material::default() };
    let green = renderer.material(gpu, &green, Maps::default(), true);
    let things = [Thing { mesh: &mesh, part: 0..6, material: &green, places: 0..1, away: 0 }];
    let view = Eye::around([0.0; 3], away, 0.0, 0.0, 1.0).view(1.0).clearing(clear);
    let suns = renderer.suns(&view, &LIGHT);
    let all = pixels(gpu, FORMAT, SIZE, |window, w, h| {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        renderer.begin(gpu, &mut encoder, (w, h));
        let world = World {
            light: &LIGHT,
            time: 0.0,
            land: None,
            places: &[Place::new([0.0; 3], 0.0, 1.0)],
            things: &things,
            stamps: None,
            suns: &suns,
            shading: Default::default(),
            moving: None,
            smoke: None,
        };
        renderer.prepare(gpu, &mut encoder, (w, h), &view, world);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: window,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        renderer.paint(&mut pass);
        drop(pass);
        gpu.queue.submit([encoder.finish()]);
    });
    let all = all.expect("a picture");
    let middle = (SIZE.0 * (SIZE.1 / 2) + SIZE.0 / 2) as usize * 4;
    std::array::from_fn(|i| all[middle + i])
}

/// (Every player with DirectX once had bare trees near the camera.)
#[test]
fn only_leaves_close_by_vanish() {
    let gpu = match Gpu::new(None, Gpu::instance(None)) {
        Ok(gpu) => gpu,
        // (Windows itself can draw, without any card)
        Err(e) => return assert!(!cfg!(windows), "nothing to draw with: {e}"),
    };
    println!("drawn with {}", gpu.name);
    let green = |[r, g, b, _]: [u8; 4]| g > 60 && g > r + 20 && g > b + 20;
    let there = leaf(&gpu, 10.0, 0.0);
    assert!(green(there), "a leaf: {there:?}");
    assert_eq!(leaf(&gpu, 10.0, 1.0), there, "a leaf far enough away, with {}", gpu.name);
    let gone = leaf(&gpu, 0.4, 1.0);
    assert!(!green(gone), "a leaf before the eye is still there: {gone:?}, with {}", gpu.name);
}
