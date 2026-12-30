// SPDX-License-Identifier: GPL-3.0-or-later

//! For cards that cannot tell their times, as those of many telephones: a thread waits until each picture is done,
//! and looks at the clock.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// A picture is given up if the card takes longer.
const LONGEST: Duration = Duration::from_secs(2);

type Order = (u32, Instant, wgpu::SubmissionIndex);

pub(crate) struct Waiter {
    orders: Sender<Order>,
    /// Steps of the size of a picture, and its milliseconds. (Locked by nobody: only so can threads share a renderer)
    times: Mutex<Receiver<(u32, f32)>>,
}

/// For a picture whose time somebody wants to know.
pub struct Ticket {
    steps: u32,
    orders: Sender<Order>,
}

impl Ticket {
    /// The card has just got it.
    pub fn handed(self, picture: wgpu::SubmissionIndex) {
        // (nobody may be there any more)
        _ = self.orders.send((self.steps, Instant::now(), picture));
    }
}

impl Waiter {
    /// None if the system has no thread for it.
    pub fn new(device: &wgpu::Device) -> Option<Waiter> {
        let (orders, pictures) = channel::<Order>();
        let (tell, times) = channel();
        let device = device.clone();
        let work = move || {
            let mut busy = Busy::default();
            for (steps, handed, picture) in pictures {
                let wait = wgpu::PollType::Wait { submission_index: Some(picture), timeout: Some(LONGEST) };
                let there = device.poll(wait).is_ok();
                let time = busy.until(handed, Instant::now());
                if there && tell.send((steps, time.as_secs_f32() * 1000.0)).is_err() {
                    break;
                }
            }
        };
        std::thread::Builder::new().name("3d wait".into()).spawn(work).ok()?;
        Some(Waiter { orders, times: Mutex::new(times) })
    }

    /// The pictures that are done since it was asked the last time.
    pub fn look(&mut self) -> Vec<(u32, f32)> {
        self.times.get_mut().map_or(Vec::new(), |times| times.try_iter().collect())
    }

    pub fn ticket(&self, steps: u32) -> Ticket {
        Ticket { steps, orders: self.orders.clone() }
    }
}

/// A card begins with a picture when it has it and the last one is done.
#[derive(Default)]
struct Busy {
    free: Option<Instant>,
}

impl Busy {
    fn until(&mut self, handed: Instant, done: Instant) -> Duration {
        let begun = self.free.map_or(handed, |free| free.max(handed));
        self.free = Some(done);
        done.saturating_duration_since(begun)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_before_a_picture_is_not_its_own() {
        let now = Instant::now();
        let at = |ms| now + Duration::from_millis(ms);
        let mut busy = Busy::default();
        let times = [(0, 10), (16, 30), (20, 45), (70, 75)].map(|(handed, done)| busy.until(at(handed), at(done)).as_millis());
        assert_eq!(times, [10, 14, 15, 5]);
    }
}
