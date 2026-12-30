//! The numbers in the upper right corner of a match (`crate::pulse`): one line of large letters on the same dark
//! ground as the sign of the peace, also in the look of the original. Each has a place of its own that is wide
//! enough for whatever it may say, so that nothing moves when the numbers change. Below it is a line of small
//! letters while something slows the match down, and whoever points at them reads more about that.

use super::Ui;
use crate::objects::SpriteCache;
use crate::pulse::{Brake, By, times};
use crate::sprite::{Batch, SpriteRef};
use crate::text::{Align, CALM, ROW, SLOWS};

/// The white letters with a shadow, larger than they are in a list.
const LETTERS: u8 = ROW;
const PX: f32 = 15.0;
/// How large they are here, and those of the peace.
pub(super) const SIZE: f32 = 20.0;
/// How high the ground is, and its colour.
pub(super) const HIGH: f32 = 28.0;
pub(super) const DARK: [u8; 4] = [0, 0, 0, 160];
/// Between two numbers, between two things that belong together, and to the edge of the window.
const GAP: f32 = 18.0;
const NEAR: f32 = 6.0;
const SIDE: f32 = 12.0;

/// The line below: white letters of the size of [`SLOWS`] and [`CALM`], how high it is with what is free
/// below it, and what is between its two halves.
const SMALL: u8 = 11;
const LOW: f32 = 19.0;
const BELOW: f32 = 4.0;
const APART: f32 = 14.0;

/// What the label of the pointer calls them ([`crate::label::Label`]).
pub(super) const LABEL: u64 = 1 << 50;
/// The box with more about them: how wide, its ground and edge, its lines, the last one's, and the letters that are not
/// bold (with the size of the others).
const BOX: f32 = 290.0;
const GROUND: [u8; 4] = [18, 14, 10, 237];
const EDGE: [u8; 4] = [255, 255, 255, 71];
const LINE: f32 = 21.0;
const LAST: f32 = 18.0;
const THIN: u8 = 9;
const THIN_K: f32 = 14.0 / 15.0;
const LAST_K: f32 = 13.0 / 15.0;

/// The same with the widest digits, and with three of them where there may be so many.
pub(super) fn widest(text: &str) -> String {
    text.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect()
}

/// What it may become: more digits come at the left, and the rest stays where it is.
fn place_of(text: &str) -> String {
    let digits = |least: usize| "0".repeat(text.chars().filter(char::is_ascii_digit).count().max(least));
    match text.rsplit_once(' ') {
        Some((_, "FPS")) => format!("{} FPS", digits(3)),
        Some((from, "ms)")) if from.starts_with('(') => format!("({} ms)", digits(3)),
        _ if text.contains(':') && text.len() < 8 => "00:00:00".into(),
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

/// There is room for only one of several.
fn first_goes(wide: &[f32], left: f32, right: f32) -> bool {
    wide.len() > 1 && places(wide, left, right).len() < 2
}

/// The line below: what it is about, how fast, and why.
fn below(b: Brake) -> (u8, String, String, String) {
    let (font, whose) = if b.by == By::Machine { (CALM, tr!("pulse-now")) } else { (SLOWS, tr!("pulse-for-all")) };
    let why = match b.by {
        By::Machine if crate::touch::is_phone() => tr!("pulse-by-device"),
        By::Machine => tr!("pulse-by-machine"),
        By::Us => tr!("pulse-by-us"),
        By::Others => tr!("pulse-by-others"),
    };
    (font, whose, times(b.reached), why)
}

/// What can be done about it.
fn advice(b: Brake) -> String {
    match b.by {
        By::Machine if crate::touch::is_phone() => tr!("pulse-device-does", speed = times(b.reached).as_str()),
        By::Machine => tr!("pulse-machine-does", speed = times(b.reached).as_str()),
        By::Us => tr!("pulse-us-help"),
        By::Others => tr!("pulse-others-help"),
    }
}

impl Ui {
    /// What stands there now, from the corner on: what may come and go is the farthest from it. What belongs
    /// together is one of them.
    fn pulse_shown(&self) -> Vec<Vec<String>> {
        // (a bar in this corner may have the time with it, or the one in the middle)
        let twice = self.bar_tells_time || self.glance.has_clock() && self.bar_has_time();
        if self.pulse_hidden {
            let time = self.pulse.stays().into_iter().filter(|_| !twice);
            return time.map(|t| vec![t]).collect();
        }
        let p = self.pulse.clone();
        // (its place is there also while it is not known, and is not wider than for three digits)
        let way = p.pace.as_ref().and_then(|p| p.net).map(|ms| ms.map_or("(– ms)".into(), |ms| format!("({} ms)", ms.min(999))));
        let speed = p.pace.map(|p| p.wanted).filter(|s| (s - 1.0).abs() > 0.01).map(|s| vec![tr!("pulse-speed"), times(s)]);
        let rate = p.rate.map(|rate| std::iter::once(rate).chain(way).collect());
        [rate, p.time.filter(|_| !twice).map(|t| vec![t]), speed].into_iter().flatten().collect()
    }

    /// The bar over the land shows the time: nobody has hidden it, or nobody can.
    pub(super) fn bar_has_time(&self) -> bool {
        !self.script.clock_off || !crate::options::clock_may_go()
    }

    /// What slows the match down, where that is told.
    fn pulse_brake(&self) -> Option<Brake> {
        self.pulse.pace.as_ref()?.brake.filter(|_| !self.pulse_hidden)
    }

    /// How much of the corner they take.
    pub(super) fn pulse_height(&self) -> f32 {
        match (self.pulse_shown().is_empty(), self.pulse_brake()) {
            (true, _) => 0.0,
            (_, None) => HIGH,
            (_, Some(_)) => HIGH + LOW + BELOW,
        }
    }

    /// They tell the time, so that no other clock has to.
    pub(super) fn pulse_tells_time(&self) -> bool {
        self.pulse.time.is_some() && (!self.pulse_hidden || !crate::options::clock_may_go())
    }

    /// They are at this place.
    pub(super) fn on_pulse(&self, x: f32, y: f32) -> bool {
        self.pulse_at.is_some_and(|[l, t, w, h]| x >= l && y >= t && x < l + w && y < t + h)
    }

    /// As wide as a speed ever is: "0,7×" and "13×" have the same place.
    fn speed_place(&mut self, text: &str, font: u8) -> f32 {
        [&times(0.5), &times(10.0), text].map(|t| self.text.line_width(&widest(t), font)).into_iter().fold(0.0, f32::max)
    }

    pub(super) fn draw_pulse(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, cache: &mut SpriteCache, batch: &mut Batch, white: &SpriteRef) {
        self.pulse_at = None;
        let shown = self.pulse_shown();
        let k = SIZE / PX;
        // each part of each, and how wide its place is
        let mut parts: Vec<Vec<(String, f32)>> = Vec::new();
        for all in shown {
            let of_speed = all.len() == 2 && all[1].ends_with('×');
            let mut wide = |(n, text): (usize, String)| {
                let w = if of_speed && n == 1 { self.speed_place(&text, LETTERS) } else { self.text.line_width(&place_of(&text), LETTERS) };
                (text, (w * k).ceil())
            };
            parts.push(all.into_iter().enumerate().map(&mut wide).collect());
        }
        let mut wide: Vec<f32> = parts.iter().map(|p| p.iter().map(|p| p.1).sum::<f32>() + NEAR * (p.len() - 1) as f32).collect();
        let (right, y) = (self.corner_right(), self.glance.height());
        let left = super::edges::WIDTH.max(self.map_shape().w as f32);
        // (on a narrow phone the time goes before the pictures a second)
        let time_next = parts.get(1).zip(self.pulse.time.as_ref()).is_some_and(|(next, time)| next[0].0 == *time);
        if time_next && first_goes(&wide, left, right) {
            parts.remove(0);
            wide.remove(0);
        }
        let ends = places(&wide, left, right);
        let Some((end, w)) = ends.last().zip(wide.get(ends.len().saturating_sub(1))) else { return };
        let mut from = end - w - SIDE;
        // (where there is no room for the line below, its letters are smaller)
        let low = self.pulse_brake().map(|b| {
            let (font, whose, speed, why) = below(b);
            let [a, c] = [&whose, &why].map(|t| self.text.line_width(t, font));
            let b = self.speed_place(&speed, font);
            let k = ((right - left - 2.0 * SIDE) / (a + NEAR + b + APART + c)).min(1.0);
            (font, k, [(whose, a * k), (speed, b * k), (why, c * k)])
        });
        if let Some((_, k, [a, b, c])) = &low {
            from = from.min(right - 2.0 * SIDE - (a.1 + b.1 + c.1 + (NEAR + APART) * k).ceil());
        }
        let all = [from, y, right - from, self.pulse_height()];
        self.pulse_at = Some(all);
        batch.push_rect(white, all, DARK);
        for (of, end) in parts.iter().zip(ends) {
            let mut end = end;
            for (text, w) in of.iter().rev() {
                self.text.draw_styled(device, queue, &mut cache.atlas, batch, text, LETTERS, [end - w, y, *w, HIGH], Align::Right, true, k, false, false);
                end -= w + NEAR;
            }
        }
        if let Some((font, k, [whose, speed, why])) = low {
            let (x, y) = (from + SIDE, y + HIGH);
            let lines = [
                (whose.0, font, [x, y, whose.1, LOW], Align::Left),
                (speed.0, font, [x + whose.1 + NEAR * k, y, speed.1, LOW], Align::Right),
                (why.0, SMALL, [right - SIDE - why.1, y, why.1, LOW], Align::Right),
            ];
            for (text, font, r, align) in lines {
                self.text.draw_styled(device, queue, &mut cache.atlas, batch, &text, font, r, align, true, k, false, false);
            }
        }
    }

    /// More about the speed, for whoever points at the numbers or has tapped on them.
    pub(super) fn draw_pulse_told(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, cache: &mut SpriteCache, batch: &mut Batch, white: &SpriteRef) {
        let pointed = !self.touch && self.on_pulse(self.pointer.0, self.pointer.1) && self.label.spot().is_some();
        let Some([_, top, _, high]) = self.pulse_at.filter(|_| pointed || self.touch && self.pulse_open) else { return };
        let Some(pace) = self.pulse.pace.clone() else { return };
        let right = self.corner_right();
        let w = BOX.min(right - 2.0 * SIDE);
        let inner = w - 2.0 * SIDE;
        let mut rows = vec![(tr!("pulse-set"), times(pace.wanted), THIN, THIN_K)];
        if let Some(b) = pace.brake {
            let (font, whose, speed, _) = below(b);
            rows.push(if b.by == By::Machine { (whose, speed, THIN, THIN_K) } else { (whose, speed, font, 1.0) });
        }
        let last = pace.brake.map(advice).map_or(Vec::new(), |t| crate::painter::wrap(&t, inner / LAST_K, |s| self.text.line_width(s, THIN)));
        let end = if last.is_empty() { 0.0 } else { 7.0 + LAST * last.len() as f32 };
        let h = 18.0 + LINE * (1 + rows.len()) as f32 + end;
        let spot = self.label.spot().filter(|_| super::explain::at_pointer(self.touch));
        let (x, y) = match spot {
            Some(spot) => super::explain::under(spot, [w, h], [right - SIDE, self.screen.1 as f32]).into(),
            None => ((right - SIDE - w).round(), top + high + 8.0),
        };
        batch.push_rect(white, [x, y, w, h], GROUND);
        for r in [[x, y, w, 1.0], [x, y + h - 1.0, w, 1.0], [x, y + 1.0, 1.0, h - 2.0], [x + w - 1.0, y + 1.0, 1.0, h - 2.0]] {
            batch.push_rect(white, r, EDGE);
        }
        let (x, mut y) = (x + SIDE, y + 9.0);
        let mut draw = |text: &str, font: u8, k: f32, y: f32, h: f32, align: Align| {
            self.text.draw_styled(device, queue, &mut cache.atlas, batch, text, font, [x, y, inner, h], align, true, k, false, false);
        };
        draw(&tr!("pulse-title"), SMALL, 1.0, y, LINE, Align::Left);
        for (name, speed, font, k) in &rows {
            y += LINE;
            draw(name, *font, *k, y, LINE, Align::Left);
            draw(speed, *font, *k, y, LINE, Align::Right);
        }
        y += LINE + 7.0;
        for line in &last {
            draw(line, THIN, LAST_K, y, LAST, Align::Left);
            y += LAST;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pulse::{Paced, Pulse};

    /// Whatever the numbers are and whatever comes beside them, nothing moves; and nothing lies on the panel.
    #[test]
    fn nothing_moves() {
        for (few, many) in [("1 FPS", "144 FPS"), ("– FPS", "999 FPS"), ("(4 ms)", "(250 ms)"), ("(– ms)", "(999 ms)"), ("0:00:01", "9:48:57"), ("9:59:59", "10:00:00")] {
            assert_eq!(place_of(few), place_of(many));
        }
        assert_eq!(widest("Peace: 59:31"), "Peace: 00:00");
        let first = |wide: &[f32]| places(wide, 210.0, 800.0)[0];
        assert_eq!(first(&[50.0]), 788.0);
        assert_eq!(places(&[50.0, 44.0, 30.0], 210.0, 800.0), [788.0, 720.0, 658.0]);
        // (a phone held upright)
        assert_eq!(places(&[50.0, 44.0, 30.0], 210.0, 360.0), [348.0, 280.0]);
        assert_eq!(places(&[50.0], 210.0, 230.0).len(), 1);
        assert_eq!([360.0, 300.0].map(|right| first_goes(&[50.0, 44.0, 30.0], 210.0, right)), [false, true]);
        assert!(!first_goes(&[50.0], 210.0, 230.0));
    }

    /// Once is enough: where the bar at the upper edge has the time, the other numbers stay, and no
    /// other clock comes in its place (with the installed game only).
    #[test]
    fn the_time_is_told_once() {
        let Some(dir) = wusel_formats::install::find() else { return };
        let rules = wusel_game::rules::Rules::load(&dir, false).unwrap();
        let mut ui = Ui::new(&dir, 0, rules.names()).unwrap();
        let some = |s: &str| Some(s.to_owned());
        ui.pulse = Pulse { time: some("0:00:23"), rate: some("60 FPS"), delay: some("40 ms"), speed: None, pace: Some(Paced { wanted: 1.0, brake: None, net: Some(Some(40)) }) };
        assert_eq!(ui.pulse_shown(), [vec!["60 FPS", "(40 ms)"], vec!["0:00:23"]]);
        // no key hides it, only what is beside it
        ui.pulse_hidden = true;
        assert_eq!(ui.pulse_shown(), [["0:00:23"]]);
        assert!(ui.pulse_tells_time());
        ui.script.clock_off = true;
        assert!(ui.bar_has_time());
        (ui.pulse_hidden, ui.script.clock_off) = (false, false);
        ui.bar_tells_time = true;
        assert_eq!(ui.pulse_shown(), [["60 FPS", "(40 ms)"]]);
        assert!(ui.pulse_tells_time());
        // the speed is there unless it is the usual one, and a line below only while something slows the match down
        for (wanted, reached, shown, high) in [(1.0, None, 1, HIGH), (30.0, None, 2, HIGH), (30.0, Some(13.0), 2, HIGH + LOW + BELOW), (1.0, Some(0.7), 1, HIGH + LOW + BELOW)] {
            ui.pulse.pace = Some(Paced { wanted, brake: reached.map(|reached| Brake { reached, by: By::Machine }), net: None });
            assert_eq!((ui.pulse_shown().len(), ui.pulse_height()), (shown, high), "{wanted} {reached:?}");
        }
        let place = |ui: &mut Ui, s: f32| ui.speed_place(&times(s), LETTERS);
        assert_eq!(place(&mut ui, 0.5), place(&mut ui, 60.0));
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
