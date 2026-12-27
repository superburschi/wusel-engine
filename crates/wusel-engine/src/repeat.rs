// SPDX-License-Identifier: GPL-3.0-or-later

//! The last picture once more, when the window has come to rest.
//!
//! A picture can be lost on its way to the screen: the system refuses it because the window has just
//! changed, or takes it and shows the one before for good, as a phone does that is very busy. Nobody
//! tells the program. While something moves the next picture mends it. But where the pages stand
//! still (without a graphics card they do at once) the menu was open, and what was seen was
//! the title of the start.

use std::time::{Duration, Instant};

/// So long after the last picture it comes again, and once more so long after that.
const AFTER: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(4)];

pub struct Repeat {
    /// The last picture, or when it was asked for again.
    since: Instant,
    done: usize,
    /// The next picture is a repeated one.
    asked: bool,
}

impl Repeat {
    pub fn new(now: Instant) -> Self {
        // (there is no picture yet)
        Self { since: now, done: AFTER.len(), asked: false }
    }

    /// A picture was handed to the system.
    pub fn shown(&mut self, now: Instant) {
        self.since = now;
        if !std::mem::take(&mut self.asked) {
            self.done = 0;
        }
    }

    /// Whether to ask for the picture again.
    pub fn is_due(&mut self, now: Instant) -> bool {
        let due = AFTER.get(self.done).is_some_and(|a| now.saturating_duration_since(self.since) >= *a);
        if due {
            // (counted here: what stands there may have no new picture to show)
            (self.since, self.asked) = (now, true);
            self.done += 1;
        }
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How often it is asked for in so many seconds, looked at 20 times a second.
    fn asked(r: &mut Repeat, from: Instant, seconds: u32, drawn: bool) -> u32 {
        (0..seconds * 20).fold(0, |n, i| {
            let now = from + Duration::from_millis(50) * i;
            let due = r.is_due(now);
            if due && drawn {
                r.shown(now);
            }
            n + u32::from(due)
        })
    }

    #[test]
    fn a_picture_at_rest_comes_twice_more_and_no_oftener() {
        let t = Instant::now();
        let mut r = Repeat::new(t);
        assert_eq!(asked(&mut r, t, 20, true), 0, "nothing was shown yet");
        let t = t + Duration::from_secs(20);
        r.shown(t);
        assert_eq!(asked(&mut r, t, 60, true), 2);
        // the next one that is new begins it again
        let t = t + Duration::from_secs(60);
        r.shown(t);
        assert_eq!(asked(&mut r, t, 60, false), 2, "also if it is not drawn");
    }

    #[test]
    fn what_moves_is_not_repeated() {
        let t = Instant::now();
        let mut r = Repeat::new(t);
        for i in 0..1000 {
            let now = t + Duration::from_millis(33) * i;
            assert!(!r.is_due(now));
            r.shown(now);
        }
    }
}
