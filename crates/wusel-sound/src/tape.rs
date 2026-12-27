// SPDX-License-Identifier: GPL-3.0-or-later

//! What is heard right now, for a film of it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

/// What one output has played since somebody asked last.
pub struct Heard {
    /// Which of them; the same number as long as it is open.
    pub line: usize,
    /// Frames per second.
    pub rate: u32,
    /// Left, right, left …
    pub samples: Vec<f32>,
    /// When the last of them came.
    pub at: Instant,
}

static ON: AtomicBool = AtomicBool::new(false);
static HEARD: Mutex<Vec<Heard>> = Mutex::new(Vec::new());

/// Nobody has asked for so many seconds: the rest is not kept.
const MOST: usize = 20;

/// Begins with it, or ends it.
pub fn keep(on: bool) {
    HEARD.lock().unwrap_or_else(PoisonError::into_inner).clear();
    ON.store(on, Ordering::Relaxed);
}

/// What has been played since the last time.
pub fn take() -> Vec<Heard> {
    std::mem::take(&mut HEARD.lock().unwrap_or_else(PoisonError::into_inner))
}

/// An output plays this.
pub(crate) fn plays(line: usize, rate: u32, mixed: &[f32]) {
    if !ON.load(Ordering::Relaxed) {
        return;
    }
    let mut all = HEARD.lock().unwrap_or_else(PoisonError::into_inner);
    let at = Instant::now();
    match all.iter_mut().find(|h| h.line == line) {
        Some(h) if h.samples.len() < MOST * 2 * rate as usize => {
            h.samples.extend_from_slice(mixed);
            h.at = at;
        }
        Some(_) => {}
        None => all.push(Heard { line, rate, samples: mixed.to_vec(), at }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_output_for_itself() {
        plays(1, 48_000, &[1.0, 1.0]);
        assert!(take().is_empty(), "nobody asked");
        keep(true);
        plays(1, 48_000, &[0.1, 0.2]);
        plays(2, 44_100, &[0.5, 0.5]);
        plays(1, 48_000, &[0.3, 0.4]);
        let all: Vec<_> = take().into_iter().map(|h| (h.line, h.rate, h.samples)).collect();
        assert_eq!(all, [(1, 48_000, vec![0.1, 0.2, 0.3, 0.4]), (2, 44_100, vec![0.5, 0.5])]);
        assert!(take().is_empty());
        keep(false);
        plays(1, 48_000, &[1.0, 1.0]);
        assert!(take().is_empty());
    }
}
