// SPDX-License-Identifier: GPL-3.0-or-later

//! Small pictures of whole things, from all sides. What is far away is drawn as the one that shows
//! the side the viewer sees: two triangles instead of hundreds. They tell colours and directions,
//! so the light falls on them as on the thing itself.

use std::ops::Range;

use wusel_gpu::gpu::Gpu;
use wusel_model::Alpha;

use crate::Vec3;
use crate::draw::{ALONE, DEPTH, FILTER, PICTURE, Renderer, STACK, UNIFORM, bind, buffers, depth, layout, uniform};
use crate::load::Loaded;

/// So many sides in a row and so many rows, as in `stamp.wgsl`.
const SIDES: u32 = 8;
/// Dots of a picture along a side.
const DOTS: u32 = 48;
/// They are painted so many times larger first, two to the power of this.
const LARGER: u32 = 2;
/// Sizes that are kept; the directions have one less and are half as large.
const SIZES: u32 = 5;
/// More things than this have no pictures.
pub(crate) const MOST: usize = 256;

const COLOUR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const NORMAL: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Stamp {
    middle: Vec3,
    radius: f32,
}

/// What makes them.
pub(crate) struct Press {
    stamp: wgpu::RenderPipeline,
    halve: wgpu::RenderPipeline,
    model_layout: wgpu::BindGroupLayout,
    halve_layout: wgpu::BindGroupLayout,
    pub(crate) layout: wgpu::BindGroupLayout,
}

/// The pictures of many things.
pub struct Stamps {
    bind: wgpu::BindGroup,
}

/// Where such pictures stand: number of the thing, and which of the world's places.
pub type Stood = (u32, Range<u32>);

impl Press {
    pub fn new(device: &wgpu::Device, material: &wgpu::BindGroupLayout, shader: &wgpu::ShaderModule) -> Press {
        let model_layout = layout(device, &[UNIFORM]);
        let halve_layout = layout(device, &[PICTURE, PICTURE, FILTER]);
        let make = |[vertex, fragment]: [&str; 2], layouts: &[Option<&wgpu::BindGroupLayout>], hides: bool| {
            let buffers = if hides { buffers(ALONE) } else { Vec::new() };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fragment),
                layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("3d stamps"),
                    bind_group_layouts: layouts,
                    immediate_size: 0,
                })),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(COLOUR.into()), Some(NORMAL.into())],
                }),
                primitive: Default::default(),
                depth_stencil: hides.then(|| wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Press {
            stamp: make(["vs_stamping", "fs_stamping"], &[Some(&model_layout), Some(material)], true),
            halve: make(["vs_halved", "fs_halved"], &[Some(&halve_layout)], false),
            layout: layout(device, &[UNIFORM, FILTER, STACK, STACK]),
            model_layout,
            halve_layout,
        }
    }
}

impl Renderer {
    /// Makes the pictures of these: a mesh of a model, with the middle and the radius of a ball around it.
    pub fn stamps(&self, gpu: &Gpu, of: &[(&Loaded, usize, (Vec3, f32))]) -> Stamps {
        let (device, press) = (&gpu.device, &self.press);
        let of = &of[..of.len().min(MOST)];
        let texture = |size, sizes, layers, format, more| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("3d stamps"),
                size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: layers },
                mip_level_count: sizes,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | more,
                view_formats: &[],
            })
        };
        // A sheet for one thing after the other, with all its smaller sizes
        let large = (SIDES * DOTS) << LARGER;
        let drawn = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let sheets = [COLOUR, NORMAL].map(|f| texture(large, LARGER + SIZES, 1, f, drawn | wgpu::TextureUsages::COPY_SRC));
        let hidden = texture(large, 1, 1, DEPTH, drawn).create_view(&Default::default());
        let sizes: Vec<[wgpu::TextureView; 2]> = (0..LARGER + SIZES)
            .map(|level| {
                sheets.each_ref().map(|sheet| {
                    sheet.create_view(&wgpu::TextureViewDescriptor {
                        base_mip_level: level,
                        mip_level_count: Some(1),
                        ..Default::default()
                    })
                })
            })
            .collect();
        let halves: Vec<_> = sizes
            .iter()
            .map(|[colour, normal]| {
                let view = wgpu::BindingResource::TextureView;
                bind(device, &press.halve_layout, vec![view(colour), view(normal), wgpu::BindingResource::Sampler(&self.stay)])
            })
            .collect();
        // All together
        let layers = of.len().max(2) as u32;
        let kept = [(COLOUR, 0), (NORMAL, 1)]
            .map(|(f, less)| texture((SIDES * DOTS) >> less, SIZES - less, layers, f, wgpu::TextureUsages::COPY_DST));

        let mut stamps = [Stamp { middle: [0.0; 3], radius: 1.0 }; MOST];
        for ((z, (model, mesh, (middle, radius))), stamp) in (0..).zip(of).zip(&mut stamps) {
            // (a little space around it, for the smaller sizes)
            *stamp = Stamp { middle: *middle, radius: radius * 1.05 };
            let buffer = uniform(device, size_of::<Stamp>());
            gpu.queue.write_buffer(&buffer, 0, bytemuck::bytes_of(stamp));
            let ball = bind(device, &press.model_layout, vec![buffer.as_entire_binding()]);
            let mut encoder = device.create_command_encoder(&Default::default());
            for (level, views) in sizes.iter().enumerate() {
                // (where nothing is there is no direction either)
                let empty = [wgpu::Color::TRANSPARENT, wgpu::Color { r: 0.5, g: 0.5, b: 0.5, a: 0.0 }];
                let targets = [0, 1].map(|i| {
                    Some(wgpu::RenderPassColorAttachment {
                        view: &views[i],
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(empty[i]), store: wgpu::StoreOp::Store },
                    })
                });
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("3d stamps"),
                    color_attachments: &targets,
                    depth_stencil_attachment: (level == 0).then(|| depth(&hidden, 0.0, wgpu::StoreOp::Discard)),
                    ..Default::default()
                });
                if level > 0 {
                    pass.set_pipeline(&press.halve);
                    pass.set_bind_group(0, &halves[level - 1], &[]);
                    pass.draw(0..3, 0..1);
                    continue;
                }
                pass.set_pipeline(&press.stamp);
                pass.set_bind_group(0, &ball, &[]);
                for thing in model.mesh(*mesh, 0..SIDES * SIDES, 0).filter(|t| t.material.alpha != Alpha::Blend) {
                    pass.set_bind_group(1, &thing.material.bind, &[]);
                    pass.set_vertex_buffer(0, thing.mesh.vertices.slice(..));
                    pass.set_index_buffer(thing.mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(thing.part, 0, thing.places);
                }
            }
            for ((sheet, kept), less) in sheets.iter().zip(&kept).zip(0..) {
                for level in 0..SIZES - less {
                    let size = (SIDES * DOTS) >> (less + level);
                    encoder.copy_texture_to_texture(
                        wgpu::TexelCopyTextureInfo { mip_level: LARGER + less + level, ..sheet.as_image_copy() },
                        wgpu::TexelCopyTextureInfo {
                            mip_level: level,
                            origin: wgpu::Origin3d { x: 0, y: 0, z },
                            ..kept.as_image_copy()
                        },
                        wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
                    );
                }
            }
            gpu.queue.submit([encoder.finish()]);
        }
        let all = uniform(device, size_of_val(&stamps));
        gpu.queue.write_buffer(&all, 0, bytemuck::cast_slice(&stamps));
        let [colours, normals] = kept.map(|t| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            })
        });
        let resources = vec![
            all.as_entire_binding(),
            wgpu::BindingResource::Sampler(&self.stay),
            wgpu::BindingResource::TextureView(&colours),
            wgpu::BindingResource::TextureView(&normals),
        ];
        Stamps { bind: bind(device, &press.layout, resources) }
    }
}

impl Stamps {
    /// (the places are bound already, as for everything that stands somewhere)
    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, stood: &[Stood]) {
        pass.set_bind_group(1, &self.bind, &[]);
        for (number, places) in stood {
            pass.draw(number * 6..number * 6 + 6, places.clone());
        }
    }
}
