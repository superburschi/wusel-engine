// SPDX-License-Identifier: GPL-3.0-or-later

//! The ground of a view that stays from one picture to the next, for machines that draw without a
//! card: when the view moves, what is already there moves along, and only what comes into it or has
//! changed is drawn. The view has to move by whole pixels ([`whole`]).

use crate::camera::Camera;

const SHADER: &str = r#"
@group(0) @binding(0) var ground: texture_2d<f32>;

struct Out { @builtin(position) pos: vec4<f32>, @location(0) at: vec2<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    // one triangle covering the view
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return Out(vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv * vec2<f32>(textureDimensions(ground)));
}

@fragment
fn fs(i: Out) -> @location(0) vec4<f32> {
    return textureLoad(ground, vec2<i32>(i.at), 0);
}

@fragment
fn nothing() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
}
"#;

/// x, y, width and height in pixels.
pub type Part = [u32; 4];

/// What was drawn, and where.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    size: (u32, u32),
    zoom: f32,
    /// The pixel of the land in the middle of the view.
    middle: [i64; 2],
    /// Everything else that makes it look as it does.
    stamp: u64,
}

struct Sheet {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

pub struct Stays {
    pipeline: wgpu::RenderPipeline,
    /// What is there beyond the land.
    nothing: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    /// The ground, and room for the next one.
    sheets: Option<[Sheet; 2]>,
    at: Option<Place>,
}

/// The camera moved to where a pixel of the land lies on one of the screen; `zoom`: pixels of the
/// screen for one of the land.
pub fn whole(camera: Camera, zoom: f32) -> Camera {
    Camera { center: camera.center.map(|c| (c * zoom).round() / zoom), ..camera }
}

/// Which parts are missing after the view has moved. `None`: all of it.
fn missing(before: &Place, now: &Place) -> Option<Vec<Part>> {
    if *before != (Place { middle: before.middle, ..*now }) {
        return None;
    }
    let (w, h) = (i64::from(now.size.0), i64::from(now.size.1));
    let [dx, dy] = [0, 1].map(|i| now.middle[i] - before.middle[i]);
    if dx.abs() >= w || dy.abs() >= h {
        return None;
    }
    // (a strip at one side, all the way down, and one above or below, beside it)
    let across = [if dx > 0 { w - dx } else { 0 }, 0, dx.abs(), h];
    let along = [if dx > 0 { 0 } else { -dx }, if dy > 0 { h - dy } else { 0 }, w - dx.abs(), dy.abs()];
    Some([across, along].into_iter().filter(|p| p[2] > 0 && p[3] > 0).map(|p| p.map(|v| v as u32)).collect())
}

/// So many pixels cost about as much as one more time through the corners of the whole ground.
const ONCE_MORE: u64 = 30_000;

/// The same parts in fewer: two become one where that costs less than drawing twice.
fn together(parts: &[Part]) -> Vec<Part> {
    let much = |p: &Part| u64::from(p[2]) * u64::from(p[3]);
    let around = |a: &Part, b: &Part| {
        let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
        [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y]
    };
    let mut out: Vec<Part> = Vec::new();
    for part in parts {
        let mut part = *part;
        // (one that has grown may reach the next one)
        while let Some((i, both)) = out.iter().enumerate().map(|(i, o)| (i, around(o, &part))).find(|(i, b)| much(b) <= much(&out[*i]) + much(&part) + ONCE_MORE) {
            out.swap_remove(i);
            part = both;
        }
        out.push(part);
    }
    out
}

impl Stays {
    pub fn new(dev: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("stays"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stays"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let all = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("stays"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = |entry: &str| dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("stays"),
            layout: Some(&all),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Self { pipeline: pipeline("fs"), nothing: pipeline("nothing"), layout, format, sheets: None, at: None }
    }

    /// The view is there now. What has to be drawn: parts of it, in pixels. (The caller adds what has
    /// changed on the land.) `camera`: a [`whole`] one with this `zoom`.
    pub fn go(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), size: (u32, u32), camera: &Camera, zoom: f32, stamp: u64) -> Vec<Part> {
        let size = (size.0.max(1), size.1.max(1));
        // (it lies on a pixel or between two of them, always the same: neither may waver)
        let middle = camera.center.map(|c| (f64::from(c) * f64::from(zoom) + 0.25).floor() as i64);
        let now = Place { size, zoom, middle, stamp };
        if self.sheets.is_none() || self.at.is_none_or(|p| p.size != size) {
            self.sheets = Some([self.sheet(device, size), self.sheet(device, size)]);
            self.at = None;
        }
        let before = self.at.replace(now);
        let Some(missing) = before.as_ref().and_then(|b| missing(b, &now)) else { return vec![[0, 0, size.0, size.1]] };
        if let Some(before) = before.filter(|_| !missing.is_empty())
            && let Some([ground, other]) = &mut self.sheets
        {
            let [dx, dy] = [0, 1].map(|i| middle[i] - before.middle[i]);
            // from there to here, and how much
            let from = |d: i64| (d.max(0) as u32, (-d).max(0) as u32);
            let ((x, to_x), (y, to_y)) = (from(dx), from(dy));
            let place = |texture, x, y| wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x, y, z: 0 }, ..wgpu::Texture::as_image_copy(texture) };
            let much = wgpu::Extent3d { width: size.0 - x.max(to_x), height: size.1 - y.max(to_y), depth_or_array_layers: 1 };
            let mut enc = device.create_command_encoder(&Default::default());
            enc.copy_texture_to_texture(place(&ground.texture, x, y), place(&other.texture, to_x, to_y), much);
            queue.submit([enc.finish()]);
            std::mem::swap(ground, other);
        }
        missing
    }

    fn sheet(&self, device: &wgpu::Device, (width, height): (u32, u32)) -> Sheet {
        use wgpu::TextureUsages as U;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stays"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC | U::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stays"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }],
        });
        Sheet { texture, view, bind }
    }

    /// Draws these parts of the ground again.
    pub fn draw(&self, enc: &mut wgpu::CommandEncoder, parts: &[Part], mut ground: impl FnMut(&mut wgpu::RenderPass)) {
        let (Some([sheet, other]), Some(at)) = (&self.sheets, &self.at) else { return };
        if parts.is_empty() {
            return;
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stays"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &sheet.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        for [x, y, w, h] in together(parts) {
            let (x, y) = (x.min(at.size.0), y.min(at.size.1));
            let (w, h) = (w.min(at.size.0 - x), h.min(at.size.1 - y));
            if w > 0 && h > 0 {
                pass.set_scissor_rect(x, y, w, h);
                pass.set_pipeline(&self.nothing);
                pass.set_bind_group(0, &other.bind, &[]);
                pass.draw(0..3, 0..1);
                ground(&mut pass);
            }
        }
    }

    /// The part of the view in which a rectangle of the land (left, top, right, bottom in its
    /// pixels) lies, if it is in it.
    pub fn part_of(&self, [left, top, right, bottom]: [f32; 4]) -> Option<Part> {
        let at = self.at.as_ref()?;
        let on = |v: f32, axis: usize, size: u32| f64::from(v) * f64::from(at.zoom) - at.middle[axis] as f64 + f64::from(size) / 2.0;
        let clamp = |v: f64, size: u32| v.clamp(0.0, f64::from(size)) as u32;
        let (x0, x1) = (clamp(on(left, 0, at.size.0).floor(), at.size.0), clamp(on(right, 0, at.size.0).ceil(), at.size.0));
        let (y0, y1) = (clamp(on(top, 1, at.size.1).floor(), at.size.1), clamp(on(bottom, 1, at.size.1).ceil(), at.size.1));
        (x0 < x1 && y0 < y1).then(|| [x0, y0, x1 - x0, y1 - y0])
    }

    /// The ground into the viewport of a pass.
    pub fn put(&self, pass: &mut wgpu::RenderPass) {
        if let Some([sheet, _]) = &self.sheets {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &sheet.bind, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::Gpu;

    const AT: Place = Place { size: (100, 80), zoom: 1.0, middle: [500, 300], stamp: 7 };

    /// What is copied and what is drawn cover each pixel once.
    #[test]
    fn only_what_comes_into_the_view_is_drawn() {
        for [dx, dy] in [[0, 0], [5, 0], [-5, 0], [0, 9], [3, -4], [-7, 2], [99, 79]] {
            let now = Place { middle: [500 + dx, 300 + dy], ..AT };
            let parts = missing(&AT, &now).unwrap();
            for y in 0..80i64 {
                for x in 0..100i64 {
                    let was_there = (0..100).contains(&(x + dx)) && (0..80).contains(&(y + dy));
                    let drawn = parts.iter().filter(|p| (p[0]..p[0] + p[2]).contains(&(x as u32)) && (p[1]..p[1] + p[3]).contains(&(y as u32))).count();
                    assert_eq!(drawn, usize::from(!was_there), "{dx} {dy}: {x} {y}");
                }
            }
        }
        // far away, another size, zoom or look: all of it
        for now in [Place { middle: [600, 300], ..AT }, Place { size: (100, 81), ..AT }, Place { zoom: 2.0, ..AT }, Place { stamp: 8, ..AT }] {
            assert_eq!(missing(&AT, &now), None);
        }
    }

    #[test]
    fn parts_become_fewer() {
        // a village where paths are trodden, and something far away
        let paths: Vec<Part> = (0..40).map(|i| [300 + i % 7 * 16, 200 + i * 4, 48, 40]).collect();
        let far = [1500, 900, 48, 40];
        let all: Vec<Part> = paths.iter().copied().chain([far]).collect();
        let few = together(&all);
        assert_eq!(few.len(), 2, "{few:?}");
        for p in &all {
            assert!(few.iter().any(|f| f[0] <= p[0] && f[1] <= p[1] && f[0] + f[2] >= p[0] + p[2] && f[1] + f[3] >= p[1] + p[3]), "{p:?}");
        }
        assert_eq!(together(&[]), Vec::<Part>::new());
    }

    /// A ground of vertical lines, seen from two places: the second picture is as if all of it had
    /// been drawn there.
    #[test]
    fn it_moves_along() {
        let Ok(gpu) = Gpu::new(None, Gpu::instance(None)) else {
            eprintln!("no GPU adapter: skipped");
            return;
        };
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let camera = |x: f32, y: f32| Camera { center: [x, y], zoom: 1.0 };
        let mut stays = Stays::new(&gpu.device, format);
        let show = |stays: &Stays| {
            let sheet = crate::shot::Sheet::new(&gpu, format, (64, 40));
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            {
                let view = sheet.view();
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                    })],
                    ..Default::default()
                });
                stays.put(&mut pass);
            }
            gpu.queue.submit([enc.finish()]);
            sheet.read(&gpu).unwrap()
        };
        assert_eq!(stays.go((&gpu.device, &gpu.queue), (64, 40), &camera(100.0, 50.0), 1.0, 1), [[0, 0, 64, 40]]);
        // (written instead of drawn: the pixel (x, y) of the land has the colour (x, y, 9))
        let fill = |stays: &Stays, [x, y, w, h]: Part, middle: [u32; 2]| {
            let [sheet, _] = stays.sheets.as_ref().unwrap();
            let bytes: Vec<u8> = (0..h).flat_map(|r| (0..w).flat_map(move |c| [(middle[0] + x + c) as u8, (middle[1] + y + r) as u8, 9, 255])).collect();
            let to = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x, y, z: 0 }, ..sheet.texture.as_image_copy() };
            let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None };
            gpu.queue.write_texture(to, &bytes, layout, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
        };
        fill(&stays, [0, 0, 64, 40], [100, 50]);
        let parts = stays.go((&gpu.device, &gpu.queue), (64, 40), &camera(110.0, 47.0), 1.0, 1);
        assert_eq!(parts, [[54, 0, 10, 40], [0, 0, 54, 3]]);
        for part in parts {
            fill(&stays, part, [110, 47]);
        }
        let picture = show(&stays);
        for (i, p) in picture.chunks_exact(4).enumerate() {
            let (x, y) = (i as u32 % 64, i as u32 / 64);
            assert_eq!(p, [(110 + x) as u8, (47 + y) as u8, 9, 255], "{x} {y}");
        }
        assert_eq!(stays.part_of([110.0 - 32.0, 47.0 - 20.0, 110.0 - 22.0, 47.0]), Some([0, 0, 10, 20]));
        assert_eq!(stays.part_of([300.0, 0.0, 310.0, 100.0]), None);
    }
}
