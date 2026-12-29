// SPDX-License-Identifier: GPL-3.0-or-later

//! What the player knows of the land. What they do not know is black, and where they do not see
//! what happens now it is darker: `known` in `common.wgsl` reads the picture that is made here.

use wusel_gpu::gpu::Gpu;
use wusel_land::Shape;

/// Seconds until a place that comes into sight is as bright as it can be.
const LONG: f32 = 0.6;

/// How bright each node is, on its way to how bright it shall be.
struct Fading {
    now: Vec<u8>,
    to: Vec<u8>,
    /// Those that are not yet there
    on_the_way: Vec<u32>,
    time: f32,
}

impl Fading {
    /// From now on they shall be like this.
    fn tell(&mut self, to: &[u8]) {
        for (i, (old, new)) in self.to.iter_mut().zip(to).enumerate() {
            if *old != *new {
                if *old == self.now[i] {
                    self.on_the_way.push(i as u32);
                }
                *old = *new;
            }
        }
    }

    /// Goes on to this time, and tells the first and the last node that has changed.
    fn go_on(&mut self, time: f32) -> Option<[usize; 2]> {
        let since = (time - self.time).clamp(0.0, 1.0);
        let by = (since / LONG * 255.0).min(255.0) as u8;
        // (what is less than a step is not lost)
        if by == 0 && since > 0.0 {
            return None;
        }
        self.time = time;
        if by == 0 || self.on_the_way.is_empty() {
            return None;
        }
        let all = self.on_the_way.iter().map(|i| *i as usize);
        let ends = all.fold([usize::MAX, 0], |[from, to], i| [from.min(i), to.max(i)]);
        let (now, to) = (&mut self.now, &self.to);
        self.on_the_way.retain(|i| {
            let i = *i as usize;
            now[i] = if now[i] < to[i] { now[i].saturating_add(by).min(to[i]) } else { now[i].saturating_sub(by).max(to[i]) };
            now[i] != to[i]
        });
        Some(ends)
    }
}

pub(crate) struct Mist {
    shape: Shape,
    picture: wgpu::Texture,
    nodes: Fading,
    /// Is there any place that the player does not see?
    any: bool,
}

impl Mist {
    pub fn new(gpu: &Gpu, shape: &Shape, known: &[u8]) -> Mist {
        // The first row once more below the last one, as far to the side as the map goes on there
        let (width, height) = (shape.columns as u32, shape.rows as u32 + 1);
        let picture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("3d mist"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let nodes = Fading { now: known.to_vec(), to: known.to_vec(), on_the_way: Vec::new(), time: 0.0 };
        let mist = Mist { shape: *shape, picture, any: known.iter().any(|k| *k != 255), nodes };
        mist.write(gpu, [0, shape.rows as usize - 1]);
        mist
    }

    /// One that hides nothing, for whoever has none.
    pub fn none(gpu: &Gpu) -> Mist {
        Mist::new(gpu, &Shape { columns: 1, rows: 1, field: 1.0, round: Some(0) }, &[255])
    }

    pub fn fits(&self, shape: &Shape) -> bool {
        self.shape == *shape
    }

    pub fn view(&self) -> wgpu::TextureView {
        self.picture.create_view(&Default::default())
    }

    pub fn tell(&mut self, known: &[u8]) {
        self.nodes.tell(known);
    }

    /// Goes on to this time, and tells the shader how to find a place.
    pub fn at(&mut self, gpu: &Gpu, time: f32) -> [f32; 4] {
        if let Some(ends) = self.nodes.go_on(time) {
            self.write(gpu, ends.map(|i| i / self.shape.columns as usize));
            self.any = self.nodes.now.iter().any(|k| *k != 255);
        }
        if !self.any {
            return [0.0; 4];
        }
        let Shape { field, round, .. } = self.shape;
        [1.0 / field, 1.0 / (field * wusel_land::DEEP), round.unwrap_or(0) as f32, f32::from(u8::from(round.is_some()))]
    }

    /// Tells the card about these rows.
    fn write(&self, gpu: &Gpu, [from, to]: [usize; 2]) {
        let Shape { columns, rows, .. } = self.shape;
        let wide = columns as usize;
        let put = |row: u32, bytes: &[u8]| {
            let to = wgpu::TexelCopyTextureInfo {
                texture: &self.picture,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: row, z: 0 },
                aspect: wgpu::TextureAspect::All,
            };
            let lies = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(columns as u32), rows_per_image: None };
            let size = wgpu::Extent3d { width: columns as u32, height: (bytes.len() / wide) as u32, depth_or_array_layers: 1 };
            gpu.queue.write_texture(to, bytes, lies, size);
        };
        put(from as u32, &self.nodes.now[from * wide..(to + 1) * wide]);
        // (that is the first one, or the last one of a map that ends)
        let again: Vec<u8> = (0..columns).map(|c| self.nodes.now[self.shape.index((c, rows))]).collect();
        put(rows as u32, &again);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_gets_brighter_little_by_little() {
        let mut nodes = Fading { now: vec![0, 0, 255, 255], to: vec![0, 0, 255, 255], on_the_way: Vec::new(), time: 10.0 };
        assert_eq!(nodes.go_on(11.0), None);
        nodes.tell(&[0, 255, 128, 255]);
        nodes.tell(&[0, 255, 100, 255]);
        assert_eq!(nodes.on_the_way, [1, 2]);
        // While nothing moves, neither does this
        assert_eq!(nodes.go_on(11.0), None);
        assert_eq!(nodes.go_on(11.0 + LONG / 2.0), Some([1, 2]));
        assert!((120..=130).contains(&nodes.now[1]) && (120..=135).contains(&nodes.now[2]), "{:?}", nodes.now);
        // Steps too small to be seen add up
        for i in 1..=2000 {
            nodes.go_on(11.0 + LONG / 2.0 + i as f32 * LONG / 2000.0);
        }
        assert_eq!(nodes.now, [0, 255, 100, 255]);
        assert!(nodes.on_the_way.is_empty());
        // And back while it is still on its way
        nodes.tell(&[0, 0, 100, 255]);
        nodes.go_on(11.0 + 1.6 * LONG);
        nodes.tell(&[0, 255, 100, 255]);
        nodes.go_on(20.0);
        assert_eq!((nodes.now[1], nodes.on_the_way.len()), (255, 0));
    }
}
