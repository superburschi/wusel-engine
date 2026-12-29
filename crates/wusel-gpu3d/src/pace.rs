// SPDX-License-Identifier: GPL-3.0-or-later

//! How large the picture is drawn before it is laid over the window: so large that the card is done
//! with it in time. A large window on a slow card gets a slightly softer picture, not a slower one.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use wusel_gpu::gpu::Gpu;

/// Steps there are: with all of them the picture is as large as the window.
const ALL: u32 = 20;
/// It never gets smaller than so many of them, each way.
const LEAST: u32 = 8;
/// So many pictures are measured before anything is decided.
const PICTURES: usize = 8;
/// After so many decisions to leave it a larger one is tried; each time that fails it takes twice as
/// long to the next, up to the second number.
const TRIES: [u32; 2] = [8, 256];
/// Pictures the card may still be busy with, and one more.
const SLOTS: usize = 4;

/// What is decided, without a card.
#[derive(Clone, Debug)]
struct Steps {
    /// Milliseconds a picture may take
    goal: f32,
    now: u32,
    times: Vec<f32>,
    /// Decisions until a larger one is tried, and how many it was in the beginning
    left: u32,
    wait: u32,
    /// Is this size only being tried?
    trying: bool,
}

impl Steps {
    fn new(goal: f32, now: u32) -> Steps {
        Steps { goal, now, times: Vec::new(), left: TRIES[0], wait: TRIES[0], trying: false }
    }

    /// The card took so many milliseconds for a picture with so many steps.
    fn told(&mut self, steps: u32, time: f32) {
        // (without a goal the size stays)
        if steps != self.now || time <= 0.0 || self.goal <= 0.0 {
            return;
        }
        self.times.push(time);
        if self.times.len() < PICTURES {
            return;
        }
        self.times.sort_by(f32::total_cmp);
        let time = self.times[PICTURES / 2];
        self.times.clear();
        // Most of the time goes with the number of pixels
        let fits = |part: f32| self.now as f32 * (self.goal * part / time).sqrt();
        if time > self.goal {
            let smaller = fits(0.95).floor() as u32;
            self.wait = if self.trying { (self.wait * 2).min(TRIES[1]) } else { TRIES[0] };
            self.now = smaller.min(self.now - 1).max(LEAST.min(self.now));
            (self.left, self.trying) = (self.wait, false);
            return;
        }
        if self.trying {
            (self.wait, self.trying) = (TRIES[0], false);
        }
        let room = fits(0.9).floor() as u32;
        if room > self.now + 2 {
            self.now = room.min(self.now + 4).min(ALL);
            self.left = self.wait;
            return;
        }
        // (a card that has little to do runs slower: only trying tells whether there is room)
        self.left = self.left.saturating_sub(1);
        if self.left == 0 && self.now < ALL {
            self.now += 1;
            (self.left, self.trying) = (self.wait, true);
        }
    }
}

enum Slot {
    Free,
    /// The time of a picture with so many steps will be in there
    Told(u32),
    /// It has been asked for: 1 when it is there, 2 if it never will be
    Asked(u32, Arc<AtomicU8>),
}

struct Watch {
    marks: wgpu::QuerySet,
    told: wgpu::Buffer,
    slots: Vec<(wgpu::Buffer, Slot)>,
    /// Which one the picture gets that is being drawn
    current: Option<usize>,
}

pub struct Pace {
    steps: Steps,
    /// Milliseconds of the last picture it has measured
    pub last: f32,
    /// None if the size stays as it is
    watch: Option<Watch>,
}

impl Pace {
    /// What the card must be asked for when it is opened, to find the size by itself.
    pub const NEEDS: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY;

    /// Always this part of the window's size, each way.
    pub fn fixed(part: f32) -> Pace {
        let steps = (part * ALL as f32).round() as u32;
        Pace { steps: Steps::new(0.0, steps.clamp(1, ALL)), last: 0.0, watch: None }
    }

    /// Always this part of the window's size, but [`Pace::last`] is told.
    pub fn measured(gpu: &Gpu, part: f32) -> Pace {
        Pace { steps: Pace::fixed(part).steps, ..Pace::new(gpu, f32::INFINITY) }
    }

    /// As large as the card can draw it in so many milliseconds. If the card cannot tell its times the
    /// picture is always as large as the window.
    pub fn new(gpu: &Gpu, goal: f32) -> Pace {
        let device = &gpu.device;
        let buffer = |usage| {
            let label = Some("3d pace");
            device.create_buffer(&wgpu::BufferDescriptor { label, size: 16, usage, mapped_at_creation: false })
        };
        let slot = |_| (buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ), Slot::Free);
        let watch = device.features().contains(Self::NEEDS).then(|| Watch {
            marks: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("3d pace"),
                ty: wgpu::QueryType::Timestamp,
                count: 2,
            }),
            told: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            slots: (0..SLOTS).map(slot).collect(),
            current: None,
        });
        Pace { steps: Steps::new(goal, ALL), last: 0.0, watch }
    }

    /// The size of the picture for a window of this one.
    pub fn part_of(&self, size: (u32, u32)) -> (u32, u32) {
        let part = |n: u32| (n * self.steps.now / ALL).max(1);
        (part(size.0), part(size.1))
    }

    /// Which part of the window's size that is, each way.
    pub fn part(&self) -> f32 {
        self.steps.now as f32 / ALL as f32
    }

    /// Looks at the times that have come in, and decides. The last picture has to be handed over.
    pub(crate) fn decide(&mut self, gpu: &Gpu) {
        let Some(watch) = &mut self.watch else { return };
        for (buffer, slot) in &mut watch.slots {
            if let Slot::Told(steps) = slot {
                let there = Arc::new(AtomicU8::new(0));
                let tell = there.clone();
                buffer.map_async(wgpu::MapMode::Read, .., move |done| {
                    tell.store(if done.is_ok() { 1 } else { 2 }, Ordering::Release);
                });
                *slot = Slot::Asked(*steps, there);
            }
        }
        // (does not wait)
        let _ = gpu.device.poll(wgpu::PollType::Poll);
        let one = gpu.queue.get_timestamp_period() / 1e6;
        for (buffer, slot) in &mut watch.slots {
            let Slot::Asked(steps, there) = slot else { continue };
            match there.load(Ordering::Acquire) {
                0 => continue,
                1 => {
                    if let Ok(bytes) = buffer.get_mapped_range(..) {
                        let [from, to] = [0, 8].map(|i| (0..8).fold(0u64, |n, k| n | u64::from(bytes[i + k]) << (8 * k)));
                        self.last = to.saturating_sub(from) as f32 * one;
                        self.steps.told(*steps, self.last);
                    }
                    buffer.unmap();
                }
                _ => {}
            }
            *slot = Slot::Free;
        }
    }

    /// A picture begins, and is measured if there is room for its time.
    pub(crate) fn begin(&mut self) {
        if let Some(watch) = &mut self.watch {
            watch.current = watch.slots.iter().position(|(_, slot)| matches!(slot, Slot::Free));
        }
    }

    /// For the first pass of a picture.
    pub(crate) fn first(&self) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        self.writes(true)
    }

    /// For its last.
    pub(crate) fn last(&self) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        self.writes(false)
    }

    /// For the last one if it is the first as well, unless another one was (then `first` is gone).
    pub(crate) fn both<'a>(&'a self, first: Option<wgpu::RenderPassTimestampWrites<'a>>) -> Option<wgpu::RenderPassTimestampWrites<'a>> {
        let beginning_of_pass_write_index = first.and_then(|f| f.beginning_of_pass_write_index);
        self.last().map(|last| wgpu::RenderPassTimestampWrites { beginning_of_pass_write_index, ..last })
    }

    fn writes(&self, first: bool) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let watch = self.watch.as_ref().filter(|w| w.current.is_some())?;
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &watch.marks,
            beginning_of_pass_write_index: first.then_some(0),
            end_of_pass_write_index: (!first).then_some(1),
        })
    }

    pub(crate) fn end(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let Some(watch) = &mut self.watch else { return };
        let Some(current) = watch.current.take() else { return };
        encoder.resolve_query_set(&watch.marks, 0..2, &watch.told, 0);
        encoder.copy_buffer_to_buffer(&watch.told, 0, &watch.slots[current].0, 0, 16);
        watch.slots[current].1 = Slot::Told(self.steps.now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card that needs `fixed` and, for a whole picture, `pixels` milliseconds more.
    fn run(steps: &mut Steps, pictures: usize, fixed: f32, pixels: f32) -> Vec<u32> {
        let mut all = Vec::new();
        for i in 0..pictures {
            let now = steps.now;
            let noise = 1.0 + 0.04 * ((i * 7 % 5) as f32 - 2.0) / 2.0;
            steps.told(now, (fixed + pixels * (now as f32 / ALL as f32).powi(2)) * noise);
            all.push(steps.now);
        }
        all
    }

    #[test]
    fn a_fast_card_keeps_the_whole_picture() {
        let mut steps = Steps::new(13.0, ALL);
        assert!(run(&mut steps, 5000, 2.0, 8.0).iter().all(|s| *s == ALL));
    }

    #[test]
    fn a_slow_card_finds_its_size_and_stays_there() {
        let mut steps = Steps::new(13.0, ALL);
        let all = run(&mut steps, 200_000, 3.0, 30.0);
        // 10 of 30 ms are left for pixels: 0.577 of each side
        assert!(all[100] <= 11 && all[100] >= 9, "{}", all[100]);
        let late = &all[100_000..];
        assert!(late.iter().all(|s| (10..=12).contains(s)));
        let changes = late.windows(2).filter(|w| w[0] != w[1]).count();
        assert!(changes < 110, "{changes}");
    }

    #[test]
    fn it_comes_back_when_there_is_less_to_draw() {
        let mut steps = Steps::new(13.0, ALL);
        run(&mut steps, 20_000, 3.0, 60.0);
        assert!(steps.now < 10);
        run(&mut steps, 200, 1.0, 6.0);
        assert_eq!(steps.now, ALL);
        // And never gets too small
        run(&mut steps, 500, 100.0, 100.0);
        assert_eq!(steps.now, LEAST);
    }
}
