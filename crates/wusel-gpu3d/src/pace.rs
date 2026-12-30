// SPDX-License-Identifier: GPL-3.0-or-later

//! How large the picture is drawn before it is laid over the window: so large that the card is done
//! with it in time. A large window on a slow card gets a slightly softer picture, not a slower one.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use wusel_gpu::gpu::Gpu;

use crate::care::Care;
use crate::wait::{Ticket, Waiter};

/// Steps there are: with all of them the picture is as large as the window.
const ALL: u32 = 20;
/// So many pictures are measured before anything is decided.
const PICTURES: usize = 8;
/// After so many decisions to leave it a larger one is tried; each time that fails it takes twice as
/// long to the next, up to the second number.
const TRIES: [u32; 2] = [8, 256];
/// So many decisions in a row show that the card is too slow for the smallest one, too, or far too fast for the largest.
const SLOW: u32 = 12;
const IDLE: u32 = 300;
/// Too slow means: it needs so many times the goal (with a little more than that nothing comes too late).
const LATE: f32 = 1.12;
/// Pictures the card may still be busy with, and one more.
const SLOTS: usize = 4;

/// What is decided, without a card.
#[derive(Clone, Debug)]
struct Steps {
    /// Milliseconds a picture may take
    goal: f32,
    /// It never gets smaller, each way
    least: u32,
    /// Whoever needs less than this part of the time for the largest one is far too fast
    spare: f32,
    now: u32,
    times: Vec<f32>,
    /// Decisions until a larger one is tried, and how many it was in the beginning
    left: u32,
    wait: u32,
    /// Is this size only being tried?
    trying: bool,
    /// Decisions in a row that found the smallest one too slow, and the largest one far too fast
    slow: u32,
    idle: u32,
}

impl Steps {
    fn new(goal: f32, least: u32, now: u32) -> Steps {
        Steps { goal, least, spare: 0.0, now, times: Vec::new(), left: TRIES[0], wait: TRIES[0], trying: false, slow: 0, idle: 0 }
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
        self.slow = if time > self.goal * LATE && self.now <= self.least { self.slow + 1 } else { 0 };
        self.idle = if time < self.goal * self.spare && self.now == ALL { self.idle + 1 } else { 0 };
        // Most of the time goes with the number of pixels
        let fits = |part: f32| self.now as f32 * (self.goal * part / time).sqrt();
        if time > self.goal {
            let smaller = fits(0.95).floor() as u32;
            self.wait = if self.trying { (self.wait * 2).min(TRIES[1]) } else { TRIES[0] };
            self.now = smaller.min(self.now - 1).max(self.least.min(self.now));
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

/// Who knows how long the card takes
enum Source {
    /// Nobody: the size stays as it is
    Nobody,
    Card(Watch),
    Clock(Waiter),
}

/// So many steps are this part of the window's size.
fn steps(part: f32) -> u32 {
    ((part * ALL as f32).round() as u32).clamp(1, ALL)
}

impl Watch {
    /// None if the card cannot tell its times.
    fn new(device: &wgpu::Device) -> Option<Watch> {
        let label = Some("3d pace");
        let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label, size: 16, usage, mapped_at_creation: false });
        let slot = |_| (buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ), Slot::Free);
        device.features().contains(Pace::NEEDS).then(|| Watch {
            marks: device.create_query_set(&wgpu::QuerySetDescriptor { label, ty: wgpu::QueryType::Timestamp, count: 2 }),
            told: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            slots: (0..SLOTS).map(slot).collect(),
            current: None,
        })
    }

    /// Steps and milliseconds of the pictures of which it has heard since. The last one has to be handed over.
    fn look(&mut self, gpu: &Gpu) -> Vec<(u32, f32)> {
        for (buffer, slot) in &mut self.slots {
            if let Slot::Told(steps) = slot {
                let there = Arc::new(AtomicU8::new(0));
                let tell = there.clone();
                buffer.map_async(wgpu::MapMode::Read, .., move |done| {
                    tell.store(if done.is_ok() { 1 } else { 2 }, Ordering::Release);
                });
                *slot = Slot::Asked(*steps, there);
            }
        }
        // (what has come in since is told whenever something is handed over: nobody has to ask for it)
        let one = gpu.queue.get_timestamp_period() / 1e6;
        let mut times = Vec::new();
        for (buffer, slot) in &mut self.slots {
            let Slot::Asked(steps, there) = slot else { continue };
            match there.load(Ordering::Acquire) {
                0 => continue,
                1 => {
                    if let Ok(bytes) = buffer.get_mapped_range(..) {
                        let [from, to] = [0, 8].map(|i| (0..8).fold(0u64, |n, k| n | u64::from(bytes[i + k]) << (8 * k)));
                        times.push((*steps, to.saturating_sub(from) as f32 * one));
                    }
                    buffer.unmap();
                }
                _ => {}
            }
            *slot = Slot::Free;
        }
        times
    }
}

pub struct Pace {
    steps: Steps,
    /// Milliseconds of the last picture it has measured
    pub last: f32,
    source: Source,
}

impl Pace {
    /// What the card must be asked for when it is opened. Without it a thread waits for the pictures: that is less
    /// exact.
    pub const NEEDS: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY;

    /// Always this part of the window's size, each way.
    pub fn fixed(part: f32) -> Pace {
        let steps = steps(part);
        Pace { steps: Steps::new(0.0, steps, steps), last: 0.0, source: Source::Nobody }
    }

    /// Always this part of the window's size, but [`Pace::last`] is told.
    pub fn measured(gpu: &Gpu, part: f32) -> Pace {
        let source = Watch::new(&gpu.device).map_or(Source::Nobody, Source::Card);
        Pace { source, ..Pace::fixed(part) }
    }

    /// As large as the card can draw it in so many milliseconds, within what is taken care of.
    pub fn new(gpu: &Gpu, goal: f32, care: &Care) -> Pace {
        let source = match Watch::new(&gpu.device) {
            Some(watch) => Source::Card(watch),
            None => Waiter::new(&gpu.device).map_or(Source::Nobody, Source::Clock),
        };
        let steps = Steps { spare: care.spare, ..Steps::new(goal, steps(care.least), ALL) };
        Pace { steps, last: 0.0, source }
    }

    /// It begins with this part of the window's size, each way.
    pub fn starting_at(mut self, part: f32) -> Pace {
        self.steps.now = steps(part).max(self.steps.least);
        self
    }

    /// From now on it may take so many milliseconds.
    pub fn aim(&mut self, goal: f32) {
        if self.steps.goal != goal {
            self.steps.goal = goal;
            self.steps.times.clear();
        }
    }

    /// The card has been too slow for a while, although the picture is as small as it may be: it needs less to do.
    pub fn is_short(&self) -> bool {
        self.steps.slow >= SLOW
    }

    /// The card has had hardly anything to do for a while, although the picture is as large as the window.
    pub fn is_idle(&self) -> bool {
        self.steps.idle >= IDLE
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
        let times: Vec<_> = match &mut self.source {
            Source::Nobody => return,
            Source::Card(watch) => watch.look(gpu),
            Source::Clock(waiter) => waiter.look(),
        };
        for (steps, time) in times {
            self.last = time;
            self.steps.told(steps, time);
        }
    }

    /// For whoever hands over the picture that has begun, if that is how its time is known.
    pub fn ticket(&self) -> Option<Ticket> {
        match &self.source {
            Source::Clock(waiter) => Some(waiter.ticket(self.steps.now)),
            _ => None,
        }
    }

    /// A picture begins, and is measured if there is room for its time.
    pub(crate) fn begin(&mut self) {
        if let Source::Card(watch) = &mut self.source {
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
        let Source::Card(watch) = &self.source else { return None };
        watch.current?;
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &watch.marks,
            beginning_of_pass_write_index: first.then_some(0),
            end_of_pass_write_index: (!first).then_some(1),
        })
    }

    pub(crate) fn end(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let Source::Card(watch) = &mut self.source else { return };
        let Some(current) = watch.current.take() else { return };
        encoder.resolve_query_set(&watch.marks, 0..2, &watch.told, 0);
        encoder.copy_buffer_to_buffer(&watch.told, 0, &watch.slots[current].0, 0, 16);
        watch.slots[current].1 = Slot::Told(self.steps.now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEAST: u32 = 8;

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
        let mut steps = Steps::new(13.0, LEAST, ALL);
        assert!(run(&mut steps, 5000, 2.0, 8.0).iter().all(|s| *s == ALL));
    }

    #[test]
    fn a_slow_card_finds_its_size_and_stays_there() {
        let mut steps = Steps::new(13.0, LEAST, ALL);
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
        let mut steps = Steps::new(13.0, LEAST, ALL);
        run(&mut steps, 20_000, 3.0, 60.0);
        assert!(steps.now < 10);
        run(&mut steps, 200, 1.0, 6.0);
        assert_eq!(steps.now, ALL);
        // And never gets too small
        run(&mut steps, 500, 100.0, 100.0);
        assert_eq!(steps.now, LEAST);
    }

    #[test]
    fn a_card_that_needs_less_to_do() {
        let of = |pictures, fixed, pixels| {
            let mut steps = Steps { spare: 0.3, ..Steps::new(13.0, LEAST, ALL) };
            run(&mut steps, pictures, fixed, pixels);
            (steps.slow >= SLOW, steps.idle >= IDLE)
        };
        // (once it is as small as it gets, a second or two later)
        assert_eq!((of(40, 10.0, 30.0), of(150, 10.0, 30.0)), ((false, false), (true, false)));
        // (a little too slow is not slow)
        assert_eq!(of(5000, 12.0, 10.0), (false, false));
        assert_eq!((of(100, 1.0, 1.0), of(5000, 1.0, 1.0)), ((false, false), (false, true)));
        for pixels in [10.0, 30.0, 50.0] {
            assert_eq!(of(20_000, 3.0, pixels), (false, false), "{pixels}");
        }
    }
}
