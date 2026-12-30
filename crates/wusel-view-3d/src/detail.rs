// SPDX-License-Identifier: GPL-3.0-or-later

//! How much there is to be seen: what somebody wants, or what the card turns out to have time and room for.

use wgpu::ErrorFilter;
use wusel_gpu::Gpu;
use wusel_gpu3d::{Care, Next, Pace, Renderer};

/// Milliseconds the card may take for a picture: the system needs the rest of a sixtieth of a second. If it cannot,
/// the land is drawn smaller and stretched; the interface always stays sharp.
pub const GOAL: f32 = 13.5;

/// The part of the window's size with which a weak card begins, each way.
const WEAK: f32 = 0.6;

const LAST: usize = Care::LEVELS.len() - 1;

/// As one of [`Care::LEVELS`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Detail {
    /// Somebody wants this one. Otherwise it is what the card has time for.
    pub wanted: Option<usize>,
    /// What that was the last time.
    pub known: Option<usize>,
}

/// Which of [`Care::LEVELS`] it is by now.
#[derive(Debug, Default)]
pub struct Level {
    detail: Detail,
    /// Once a card has been seen
    now: Option<usize>,
    /// A finer one is being tried
    tries: bool,
    /// The finest one there is any use in trying: beyond it one has failed
    best: usize,
}

impl Level {
    /// Before the next picture.
    pub fn set(&mut self, detail: Detail) {
        if self.detail.wanted != detail.wanted {
            self.now = None;
        }
        self.detail = detail;
    }

    /// Finds it out once more.
    pub fn forget(&mut self) {
        self.now = None;
    }

    pub fn care(&mut self, gpu: &Gpu) -> Care {
        Care::LEVELS[self.now(gpu)]
    }

    fn now(&mut self, gpu: &Gpu) -> usize {
        let Detail { wanted, known } = self.detail;
        *self.now.get_or_insert_with(|| {
            (self.tries, self.best) = (false, Care::level(gpu));
            wanted.or(known).unwrap_or(self.best).min(LAST)
        })
    }

    /// Looks whether the card suits it, with everything that is drawn with it, and changes it if not.
    pub fn look<'a>(&mut self, gpu: &Gpu, all: impl Iterator<Item = &'a Renderer>) {
        let now = self.now(gpu);
        let (mut some, mut short, mut idle) = (false, false, true);
        for renderer in all {
            if renderer.care != Care::LEVELS[now] {
                return;
            }
            (some, short, idle) = (true, short | renderer.pace.is_short(), idle & renderer.pace.is_idle());
        }
        if self.detail.wanted.is_some() || !some {
            return;
        }
        let next = self.next(now, short, idle);
        if next != now {
            log::info!("the land in 3D: detail {now} does not suit this card, now {next}");
            self.now = Some(next);
        }
    }

    /// The card is too slow for this one, or has hardly anything to do with it.
    fn next(&mut self, now: usize, short: bool, idle: bool) -> usize {
        if short && now < LAST {
            if std::mem::take(&mut self.tries) {
                self.best = now + 1;
            }
            now + 1
        } else if idle && !short && now > self.best {
            self.tries = true;
            now - 1
        } else {
            now
        }
    }

    /// The card has no room for this one: is there another?
    pub fn refused(&mut self) -> Option<usize> {
        let next = self.now.map(|now| now + 1).filter(|next| *next <= LAST)?;
        (self.now, self.best) = (Some(next), next);
        Some(next)
    }

    /// What the card has turned out to have time for, if it had to be found out and is there.
    pub fn found<'a>(&self, mut all: impl Iterator<Item = &'a Renderer>) -> Option<usize> {
        let now = self.now.filter(|_| self.detail.wanted.is_none())?;
        all.any(|renderer| renderer.care == Care::LEVELS[now]).then_some(now)
    }
}

/// The pace a picture begins with. `before`: that of the one it follows; a weak card begins with a small one, and gets
/// larger ones in a moment.
pub fn pace(gpu: &Gpu, care: &Care, before: Option<f32>) -> Pace {
    let part = before.unwrap_or(if Care::level(gpu) > 0 { WEAK } else { 1.0 });
    Pace::new(gpu, GOAL, care).starting_at(part)
}

/// What a thread has got ready for a picture of which there is more or less to be seen.
pub enum Made<T> {
    /// Another one
    New(T),
    /// For the one that is there: see [`crate::view::Show::follow`]
    Next(Box<Next>),
}

/// A card has no room for it, or cannot do it.
#[derive(Debug)]
pub struct Refused(wgpu::Error);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the card refuses it: {}", self.0)
    }
}

impl std::error::Error for Refused {}

/// What a card refuses while something is made with it is an error of that; otherwise it would be the end of
/// the program.
pub fn allowed<T>(gpu: &Gpu, make: impl FnOnce() -> anyhow::Result<T>) -> anyhow::Result<T> {
    let scopes = [ErrorFilter::Internal, ErrorFilter::OutOfMemory, ErrorFilter::Validation].map(|f| gpu.device.push_error_scope(f));
    let made = make();
    // (the last one is the first to go)
    let refused: Vec<_> = scopes.into_iter().rev().filter_map(|scope| pollster::block_on(scope.pop())).collect();
    refused.into_iter().next().map_or(made, |error| Err(Refused(error).into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_has_failed_is_not_tried_again() {
        let mut level = Level::default();
        // Something else kept the card busy for a while
        assert_eq!([level.next(0, true, false), level.next(1, true, false), level.next(2, false, false)], [1, 2, 2]);
        // It goes back up, but the finest one is too much after all
        assert_eq!([level.next(2, false, true), level.next(1, false, true), level.next(0, true, false)], [1, 0, 1]);
        assert_eq!([level.next(1, false, true), level.next(1, true, false), level.next(2, false, true)], [1, 2, 1]);
        assert_eq!([level.next(1, true, false), level.next(2, false, true), level.next(LAST, true, false)], [2, 2, LAST]);
    }
}
