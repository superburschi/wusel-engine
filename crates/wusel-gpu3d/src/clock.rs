// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the time of a picture goes on the card, for whoever wants to make it faster.

use wusel_gpu::gpu::Gpu;

/// More marks than this are not made in a picture.
const MOST: u32 = 32;

pub struct Clock {
    marks: wgpu::QuerySet,
    told: wgpu::Buffer,
    read: wgpu::Buffer,
    /// Of each mark, what was done before it; the first is only where it begins
    names: Vec<&'static str>,
}

impl Clock {
    /// What the card must be asked for when it is opened.
    pub const NEEDS: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY
        .union(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
        .union(wgpu::Features::TIMESTAMP_QUERY_INSIDE_PASSES);

    /// None if the card has no clock.
    pub fn new(gpu: &Gpu) -> Option<Clock> {
        let device = &gpu.device;
        let size = u64::from(MOST) * 8;
        let buffer = |usage| {
            let label = Some("3d clock");
            device.create_buffer(&wgpu::BufferDescriptor { label, size, usage, mapped_at_creation: false })
        };
        device.features().contains(Self::NEEDS).then(|| Clock {
            marks: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("3d clock"),
                ty: wgpu::QueryType::Timestamp,
                count: MOST,
            }),
            told: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
            names: Vec::new(),
        })
    }

    pub(crate) fn begin(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.names.clear();
        self.names.push("");
        encoder.write_timestamp(&self.marks, 0);
    }

    fn next(&mut self, name: &'static str) -> Option<u32> {
        let number = self.names.len() as u32;
        (number < MOST).then(|| {
            self.names.push(name);
            number
        })
    }

    /// Since the last mark `name` was drawn.
    pub(crate) fn mark(&mut self, pass: &mut wgpu::RenderPass<'_>, name: &'static str) {
        if let Some(number) = self.next(name) {
            pass.write_timestamp(&self.marks, number);
        }
    }

    pub(crate) fn between(&mut self, encoder: &mut wgpu::CommandEncoder, name: &'static str) {
        if let Some(number) = self.next(name) {
            encoder.write_timestamp(&self.marks, number);
        }
    }

    pub(crate) fn end(&self, encoder: &mut wgpu::CommandEncoder) {
        let many = self.names.len() as u32;
        encoder.resolve_query_set(&self.marks, 0..many, &self.told, 0);
        encoder.copy_buffer_to_buffer(&self.told, 0, &self.read, 0, u64::from(many) * 8);
    }

    /// Milliseconds of everything in the last picture, which has to be handed over. Waits for it.
    pub fn read(&self, gpu: &Gpu) -> Vec<(&'static str, f32)> {
        self.read.map_async(wgpu::MapMode::Read, .., |_| ());
        if self.names.is_empty() || gpu.device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
            return Vec::new();
        }
        let Ok(bytes) = self.read.get_mapped_range(..) else { return Vec::new() };
        let marks: Vec<u64> = bytes.chunks_exact(8).map(|b| b.iter().rev().fold(0, |n, b| n << 8 | u64::from(*b))).collect();
        drop(bytes);
        self.read.unmap();
        let one = gpu.queue.get_timestamp_period() / 1e6;
        let long = marks.windows(2).map(|m| m[1].saturating_sub(m[0]) as f32 * one);
        self.names.iter().skip(1).copied().zip(long).collect()
    }
}
