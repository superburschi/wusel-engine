//! The little yellow label with a button's name that comes up beside the
//! pointer, in the menus and in a match of Settlers IV: when it shows and
//! how it is drawn.

use crate::sprite::{Atlas, Batch, SpriteRef};
use crate::text::{Align, TextRenderer};
use std::time::{Duration, Instant};

/// How long the pointer rests on a button before its label shows …
const FIRST: Duration = Duration::from_millis(700);
/// … and on the next one while a label is there.
const NEXT: Duration = Duration::from_millis(300);
/// The same where the pointer has to rest: the next one comes sooner.
const SOON: Duration = Duration::from_millis(100);
/// So far a hand moves it that holds it still.
const STILL: f32 = 3.0;
/// How long the long explanation stays after the pointer has left.
pub const STAYS: Duration = Duration::from_millis(1000);

pub(crate) const FONT: u8 = 8;
/// Height of the label.
pub(crate) const HIGH: f32 = 19.0;
const YELLOW: [u8; 4] = [255, 255, 173, 255];

/// When and where the label of the button under the pointer shows.
#[derive(Debug, Default)]
pub struct Label {
    /// The button, the pointer on it and since when.
    on: Option<(u64, (f32, f32), Instant)>,
    wait: Duration,
    /// Clicked: no label until the pointer is on another button.
    quiet: bool,
    drawn: bool,
    /// Only a pointer that rests brings one up: whoever moves on over a button waits for nothing.
    pub rests: bool,
}

impl Label {
    /// The pointer moved: it is on the button `on` now.
    pub fn moved(&mut self, on: Option<u64>, at: (f32, f32)) {
        let shown = self.spot().is_some();
        match (&mut self.on, on) {
            // the label stays where it came up
            (Some((old, spot, since)), Some(new)) if *old == new => {
                // (from where it came to rest, not from the last message: a mouse sends many small steps)
                if !shown && (!self.rests || (at.0 - spot.0).hypot(at.1 - spot.1) > STILL) {
                    if self.rests {
                        *since = Instant::now();
                    }
                    *spot = at;
                }
            }
            _ => {
                let [first, next] = if self.rests { [FIRST, SOON] } else { [FIRST, NEXT] };
                self.wait = if shown { next } else { first };
                self.on = on.map(|n| (n, at, Instant::now()));
                (self.quiet, self.drawn) = (false, false);
            }
        }
    }

    pub fn clicked(&mut self) {
        self.quiet = true;
    }

    /// Show it without waiting (pictures without a window).
    pub fn at_once(&mut self) {
        self.wait = Duration::ZERO;
    }

    /// The place of the pointer when the label came up.
    pub fn spot(&self) -> Option<(f32, f32)> {
        let (_, at, since) = self.on?;
        (!self.quiet && since.elapsed() >= self.wait).then_some(at)
    }

    /// Whether a label came up that has not been drawn yet.
    pub fn due(&self) -> bool {
        !self.drawn && self.spot().is_some()
    }

    pub fn drawn(&mut self) {
        self.drawn = true;
    }
}

/// Draw `name` below the pointer at `at`, left of `right`; `k`: scale.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    atlas: &mut Atlas,
    text: &mut TextRenderer,
    batch: &mut Batch,
    white: &SpriteRef,
    name: &str,
    at: (f32, f32),
    right: f32,
    k: f32,
) {
    let w = (text.width(device, queue, atlas, name, FONT) + 4.0).round() * k;
    let (x, y) = (at.0.min(right - w).max(0.0).round(), (at.1 + 18.0 * k).round());
    batch.push_rect(white, [x, y, w, HIGH * k], [0, 0, 0, 255]);
    batch.push_rect(white, [x + k, y + k, w - 2.0 * k, 17.0 * k], YELLOW);
    let r = [x + 2.0 * k, y + k, w, 15.0 * k];
    text.draw_scaled(device, queue, atlas, batch, name, FONT, r, Align::Left, false, k);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_waits_stays_and_goes_with_a_click() {
        let mut l = Label::default();
        l.moved(Some(1), (5.0, 5.0));
        assert_eq!(l.spot(), None);
        l.moved(Some(1), (6.0, 5.0));
        l.at_once();
        assert!(l.due());
        l.drawn();
        l.moved(Some(1), (9.0, 9.0));
        assert_eq!((l.spot(), l.due()), (Some((6.0, 5.0)), false));
        l.clicked();
        assert_eq!(l.spot(), None);
        l.moved(Some(1), (4.0, 4.0));
        assert_eq!(l.spot(), None);
        l.moved(None, (0.0, 0.0));
        l.at_once();
        assert_eq!(l.spot(), None);
    }

    /// With a pointer that has to rest the time begins again with every step, and not with the
    /// trembling of a hand.
    #[test]
    fn a_pointer_that_moves_on_waits_again() {
        let mut l = Label { rests: true, ..Label::default() };
        l.moved(Some(1), (5.0, 5.0));
        assert_eq!(l.wait, FIRST);
        let begun = l.on.unwrap().2;
        std::thread::sleep(Duration::from_millis(5));
        l.moved(Some(1), (6.0, 6.0));
        assert_eq!(l.on.unwrap().2, begun);
        l.moved(Some(1), (16.0, 6.0));
        assert!(l.on.unwrap().2 > begun);
        // also where each step is a small one
        let begun = l.on.unwrap().2;
        std::thread::sleep(Duration::from_millis(5));
        (1..=4).for_each(|n| l.moved(Some(1), (16.0 + n as f32, 6.0)));
        assert!(l.on.unwrap().2 > begun);
        // the next one while a label is there comes at once
        l.at_once();
        assert!(l.spot().is_some());
        l.moved(Some(2), (30.0, 6.0));
        assert_eq!(l.wait, SOON);
    }
}
