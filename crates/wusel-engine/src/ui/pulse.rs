//! The numbers in the upper right corner of a match (`crate::pulse`): one line of large letters on the same dark
//! ground as the sign of the peace, also in the look of the original. Each has a place of its own that is wide
//! enough for whatever it may say, so that nothing moves when the numbers change.

use super::Ui;
use crate::objects::SpriteCache;
use crate::sprite::{Batch, SpriteRef};
use crate::text::{Align, ROW};

/// The white letters with a shadow, larger than they are in a list.
const LETTERS: u8 = ROW;
const PX: f32 = 15.0;
/// How large they are here, and those of the peace.
pub(super) const SIZE: f32 = 20.0;
/// How high the ground is, and its colour.
pub(super) const HIGH: f32 = 28.0;
pub(super) const DARK: [u8; 4] = [0, 0, 0, 160];
/// Between two numbers, and to the edge of the window.
const GAP: f32 = 18.0;
const SIDE: f32 = 12.0;

/// The same with the widest digits, and with three of them where there may be so many.
pub(super) fn widest(text: &str) -> String {
    text.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect()
}

fn place_of(text: &str) -> String {
    match text.rsplit_once(' ') {
        Some((_, unit @ ("FPS" | "ms"))) => {
            let digits = text.chars().filter(char::is_ascii_digit).count().max(3);
            format!("{} {unit}", "0".repeat(digits))
        }
        _ => widest(text),
    }
}

/// Where each of them ends that is so wide: the first in the corner, the others beside it as far
/// as there is room.
fn places(wide: &[f32], left: f32, right: f32) -> Vec<f32> {
    let mut end = right - SIDE;
    let places = wide.iter().map(|w| {
        let here = end;
        end -= w.ceil() + GAP;
        (here, here - w.ceil())
    });
    places.enumerate().take_while(|(n, (_, from))| *n == 0 || *from >= left).map(|p| p.1.0).collect()
}

impl Ui {
    /// What stands there now, from the corner on: what may come and go is the farthest from it.
    fn pulse_shown(&self) -> Vec<String> {
        if self.pulse_hidden {
            return Vec::new();
        }
        // (a bar in this corner may have the time with it, or the one in the middle)
        let twice = self.bar_tells_time || self.glance.has_clock() && !self.script.clock_off;
        let p = self.pulse.clone();
        let speed = p.speed.map(|speed| tr!("game-speed", speed = speed.as_str()));
        [p.rate, p.time.filter(|_| !twice), p.hour, p.delay, speed].into_iter().flatten().collect()
    }

    /// How much of the corner they take.
    pub(super) fn pulse_height(&self) -> f32 {
        if self.pulse_shown().is_empty() { 0.0 } else { HIGH }
    }

    /// They tell the time, so that no other clock has to.
    pub(super) fn pulse_tells_time(&self) -> bool {
        !self.pulse_hidden && self.pulse.time.is_some()
    }

    pub(super) fn draw_pulse(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, cache: &mut SpriteCache, batch: &mut Batch, white: &SpriteRef) {
        let shown = self.pulse_shown();
        let k = SIZE / PX;
        let wide: Vec<f32> = shown.iter().map(|s| self.text.line_width(&place_of(s), LETTERS) * k).collect();
        let (right, y) = (self.corner_right(), self.glance.height());
        let left = super::edges::WIDTH.max(self.map_shape().w as f32);
        let ends = places(&wide, left, right);
        let Some((end, w)) = ends.last().zip(wide.get(ends.len().saturating_sub(1))) else { return };
        let from = end - w.ceil() - SIDE;
        batch.push_rect(white, [from, y, right - from, HIGH], DARK);
        for ((text, end), w) in shown.iter().zip(ends).zip(&wide) {
            let rect = [end - w.ceil(), y, w.ceil(), HIGH];
            self.text.draw_styled(device, queue, &mut cache.atlas, batch, text, LETTERS, rect, Align::Right, true, k, false, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pulse::Pulse;

    /// Whatever the numbers are and whatever comes beside them, nothing moves; and nothing lies on the panel.
    #[test]
    fn nothing_moves() {
        for (few, many) in [("1 FPS", "144 FPS"), ("– FPS", "999 FPS"), ("4 ms", "250 ms"), ("0:00:01", "9:48:57"), ("7:05", "7:44")] {
            assert_eq!(place_of(few), place_of(many));
        }
        assert_eq!(widest("Peace: 59:31"), "Peace: 00:00");
        let first = |wide: &[f32]| places(wide, 210.0, 800.0)[0];
        assert_eq!(first(&[50.0]), 788.0);
        assert_eq!(places(&[50.0, 44.0, 30.0], 210.0, 800.0), [788.0, 720.0, 658.0]);
        // (a phone held upright)
        assert_eq!(places(&[50.0, 44.0, 30.0], 210.0, 360.0), [348.0, 280.0]);
        assert_eq!(places(&[50.0], 210.0, 230.0).len(), 1);
    }

    /// Once is enough: where the bar at the upper edge has the time, the other numbers stay, and no
    /// other clock comes in its place (with the installed game only).
    #[test]
    fn the_time_is_told_once() {
        let Some(dir) = wusel_formats::install::find() else { return };
        let rules = wusel_game::rules::Rules::load(&dir, false).unwrap();
        let mut ui = Ui::new(&dir, 0, rules.names()).unwrap();
        let some = |s: &str| Some(s.to_owned());
        ui.pulse = Pulse { time: some("0:00:23"), rate: some("60 FPS"), delay: some("40 ms"), hour: some("20:15"), speed: None };
        assert_eq!(ui.pulse_shown(), ["60 FPS", "0:00:23", "20:15", "40 ms"]);
        ui.bar_tells_time = true;
        assert_eq!(ui.pulse_shown(), ["60 FPS", "20:15", "40 ms"]);
        assert!(ui.pulse_tells_time());
        ui.pulse = Pulse { time: some("0:00:23"), ..Default::default() };
        assert_eq!(ui.pulse_height(), 0.0);
    }

    /// "You have won" can be read and pressed below the bar (with the installed game only).
    #[test]
    fn the_end_is_told_below_the_bar() {
        let Some(dir) = wusel_formats::install::find() else { return };
        let rules = wusel_game::rules::Rules::load(&dir, false).unwrap();
        let mut ui = Ui::new(&dir, 0, rules.names()).unwrap();
        ui.screen = (1200, 540);
        ui.script.banner = Some("Won".into());
        let first = |ui: &Ui| (0..540).find(|y| ui.overlay_hit(705.0, *y as f32));
        assert_eq!(first(&ui), Some(10));
        ui.bar_below = 40.0;
        assert_eq!(first(&ui), Some(44));
    }
}
