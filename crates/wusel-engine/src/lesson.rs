//! What the script of a map learns from this screen: what is in the view and what is chosen, if it
//! asks, and what was pressed and opened, in the original's lessons. All of it goes into the match
//! as orders of the player (`wusel_game::screen`), so that it is the same on every machine, in
//! replays and in savegames.

use crate::gpu::Gpu;
use crate::scene::Scene;
use crate::ui::Context;
use crate::ui::lesson_window::Mark;
use wusel_game::game::Command;
use wusel_game::grid::Pos;
use wusel_game::screen::{News, Question};

/// The buttons of a lesson's window: go on, and say it again.
pub(crate) const NEXT: u16 = 1712;
pub(crate) const AGAIN: u16 = 1711;

/// How wide the panel is.
const PANEL: f32 = 210.0;
/// So many ticks after an answer it is given again, if it did not arrive.
const PATIENCE: u32 = 50;
/// Within so many ticks the script has an answer to somebody who goes on.
const AT_ONCE: u32 = 12;

/// The colour of the sign at the place a lesson speaks of, and what is around it on light ground.
const SIGN: [u8; 4] = [80, 220, 255, 230];
const SHADE: [u8; 4] = [0, 0, 0, 150];
/// So far from the edge the sign stands for a place that is not in the view, and so long are the
/// two lines of its arrow, for a mouse.
const FROM_EDGE: f32 = 26.0;
const WING: f32 = 20.0;

/// For a place that is not within `x0, y0, x1, y1`: where at the edge its sign is, and the way it
/// points (of length 1). It is on the line from the middle to the place, `from_edge` inside.
fn at_edge([x, y]: [f32; 2], [x0, y0, x1, y1]: [f32; 4], from_edge: f32) -> Option<([f32; 2], [f32; 2])> {
    if (x0..x1).contains(&x) && (y0..y1).contains(&y) {
        return None;
    }
    let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (dx, dy) = (x - mx, y - my);
    let room = |half: f32| (half - from_edge).max(0.0);
    let k = (room(mx - x0) / dx.abs()).min(room(my - y0) / dy.abs());
    let far = dx.hypot(dy);
    Some(([mx + dx * k, my + dy * k], [dx / far, dy / far]))
}

/// When somebody went on in a lesson. Whoever presses twice at once has read one text, not two: the
/// script would pass over a step, and wait for ever for a house that it never asked for.
#[derive(Default)]
pub(crate) struct GoneOn(Option<u32>);

impl GoneOn {
    fn may(&mut self, tick: u32) -> bool {
        if self.0.is_some_and(|last| tick.checked_sub(last).is_some_and(|ticks| ticks < AT_ONCE)) {
            return false;
        }
        self.0 = Some(tick);
        true
    }

    /// The script has said something else.
    pub(crate) fn heard(&mut self) {
        self.0 = None;
    }
}

/// An answer, and the tick it was given.
pub(crate) struct Said {
    what: Question,
    yes: bool,
    at: u32,
}

impl Scene {
    /// Somebody plays here, and now.
    fn speaks(&self) -> bool {
        self.player != 0 && self.looked.is_none() && !self.session.is_replay() && !self.session.is_back()
    }

    /// Something was pressed or opened: the lessons wait for it.
    pub(crate) fn tell_script(&mut self, news: News) {
        if self.flow.info.tutorial.is_some() && self.speaks() {
            let tick = self.game().tick;
            if matches!(news, News::Space | News::Button(NEXT)) && !self.flow.gone_on.may(tick) {
                return;
            }
            self.session.command(self.player, Command::Screen { player: self.player, news });
        }
    }

    /// After every step: what the script wants to know, if the answer is another one now.
    pub(crate) fn answer_script(&mut self) {
        for news in std::mem::take(&mut self.ui.script.news) {
            self.tell_script(news);
        }
        let g = self.game();
        if g.script.asked.is_empty() || !self.speaks() {
            return;
        }
        let (tick, me) = (g.tick, self.player);
        let mut chosen = self.mil.selected.clone();
        if let Context::Building { id } = self.ui.context {
            chosen.push(id);
        }
        let answers: Vec<(Question, bool, bool)> = g
            .script
            .asked
            .iter()
            .map(|a| {
                let yes = if let Question::Seen(p) = a.what { self.sees(p) } else { g.is_chosen(a.what, &chosen) };
                (a.what, yes, a.yes.contains(&me))
            })
            .collect();
        for (what, yes, known) in answers {
            let waits = |s: &Said| s.what == what && s.yes == yes && tick.saturating_sub(s.at) < PATIENCE;
            if yes == known || self.flow.said.iter().any(waits) {
                continue;
            }
            self.flow.said.retain(|s| s.what != what);
            self.flow.said.push(Said { what, yes, at: tick });
            self.session.command(me, Command::Screen { player: me, news: News::Answer { to: what, yes } });
        }
    }

    /// The place a lesson speaks of: a pulsing frame around the cell, or an arrow at the edge if it
    /// is not in the view.
    pub(crate) fn draw_marked_place(&mut self, gpu: &Gpu, w: u32, h: u32) {
        let Some(p) = self.marked_place(w, h) else { return };
        let white = self.white(gpu);
        let beat = (self.session.game().tick % 16) as f32 / 16.0;
        let [x, y, wide, high] = self.open_land((w, h));
        let seen = self.ui.lesson_view([x, y, x + wide, y + high], p);
        // (as many times larger for a finger as the text)
        let k = self.ui.lesson_letters();
        if self.ui.has_lesson_window() {
            return self.draw_place(gpu, p, seen, k);
        }
        let Some((at, way)) = at_edge(p, seen, FROM_EDGE * k).filter(|_| crate::options::on("long_help")) else {
            let r = 14.0 + 6.0 * beat;
            for q in [
                [p[0] - r, p[1] - r, 2.0 * r, 2.0],
                [p[0] - r, p[1] + r - 2.0, 2.0 * r, 2.0],
                [p[0] - r, p[1] - r, 2.0, 2.0 * r],
                [p[0] + r - 2.0, p[1] - r, 2.0, 2.0 * r],
            ] {
                self.ui_batch.push_rect(&white, q, SIGN);
            }
            return;
        };
        // (it knocks at the edge)
        let tip = [0, 1].map(|i| at[i] + way[i] * k * (12.0 * beat - 2.0));
        let dots = [0.0, 10.0 * k].into_iter().flat_map(|back| {
            [0.7f32, -0.7].into_iter().flat_map(move |turn| {
                let (sin, cos) = turn.sin_cos();
                let line = [way[0] * cos - way[1] * sin, way[0] * sin + way[1] * cos];
                (0..=(WING * k) as u32).map(move |n| [0, 1].map(|i| tip[i] - way[i] * back - line[i] * n as f32))
            })
        });
        let dots: Vec<[f32; 2]> = dots.collect();
        for (size, colour) in [(6.0 * k, SHADE), (3.0 * k, SIGN)] {
            for d in &dots {
                self.ui_batch.push_rect(&white, [d[0] - size / 2.0, d[1] - size / 2.0, size, size], colour);
            }
        }
    }

    /// The same with the window of a lesson: signs that are seen on every ground, and beside it.
    fn draw_place(&mut self, gpu: &Gpu, p: [f32; 2], mut seen: [f32; 4], k: f32) {
        let on = (&gpu.device, &gpu.queue);
        let (cache, batch, ui) = (&mut self.sprites, &mut self.ui_batch, &mut self.ui);
        let beat = ui.beat(1.3);
        // (up and down, softly)
        let swing = (beat * std::f32::consts::TAU).sin() * 0.5 + 0.5;
        let side = 52.0 * k;
        let Some(mut edge) = at_edge(p, seen, side * 0.6) else {
            let wide = (52.0 + 16.0 * swing) * k;
            ui.draw_mark(on, cache, batch, Mark::Ring, p, [wide, wide * 0.62], 255);
            // (the arrow is above it, or below it where the view ends)
            let (off, way) = (side * 0.62 + 12.0 * k * swing, if p[1] - side * 1.35 > seen[1] { 1.0 } else { -1.0 });
            ui.draw_mark(on, cache, batch, Mark::towards([0.0, way]), [p[0], p[1] - off * way], [side; 2], 255);
            ui.draw_lesson_button(on, cache, batch, p);
            return;
        };
        if let Some([x, y, w, h]) = ui.lesson_area() {
            let near = |[ax, ay]: [f32; 2]| ax > x - side && ax < x + w + side && ay > y - side && ay < y + h + side;
            if near(edge.0) {
                // (at the edge of what is left above or below it)
                let above = y + h / 2.0 > (seen[1] + seen[3]) / 2.0;
                if above { seen[3] = y } else { seen[1] = y + h }
                edge = at_edge(p, seen, side * 0.6).unwrap_or(edge);
            }
        }
        let (at, way) = edge;
        let at = [0, 1].map(|i| at[i] - way[i] * 10.0 * k * swing);
        ui.draw_mark(on, cache, batch, Mark::towards(way), at, [side * 1.15; 2], 255);
    }

    /// Is this place in the view, beside the panel?
    fn sees(&self, p: Pos) -> bool {
        let w = &self.game().world;
        if !w.inside(p) {
            return false;
        }
        let at = crate::landscape::point_pos(p.x as u32, p.y as u32, w.height[w.idx(p)]);
        let (width, height) = self.view_size();
        let cam = &self.camera;
        let x = (at[0] - cam.center[0]) * cam.zoom + width as f32 / 2.0;
        let y = (at[1] - cam.center[1]) * cam.zoom + height as f32 / 2.0;
        (PANEL..width as f32).contains(&x) && (0.0..height as f32).contains(&y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_press_is_no_second_step() {
        let mut gone_on = GoneOn::default();
        assert!(gone_on.may(0));
        assert!(!gone_on.may(0) && !gone_on.may(AT_ONCE - 1));
        // as soon as there is something new to read, or if nothing came
        gone_on.heard();
        assert!(gone_on.may(3) && !gone_on.may(4));
        assert!(gone_on.may(3 + AT_ONCE));
        // (an older moment of the match)
        assert!(gone_on.may(1));
    }

    #[test]
    fn a_place_out_of_the_view_has_its_sign_at_the_edge() {
        let view = [209.0, 0.0, 1409.0, 800.0];
        for inside in [[210.0, 1.0], [809.0, 400.0], [1408.0, 799.0]] {
            assert_eq!(at_edge(inside, view, FROM_EDGE), None);
        }
        // straight below, to the left under the panel, and far away beyond a corner
        let whole = |p| at_edge(p, view, FROM_EDGE).map(|(at, way)| (at.map(f32::round), way));
        assert_eq!(whole([809.0, 1000.0]), Some(([809.0, 774.0], [0.0, 1.0])));
        assert_eq!(whole([100.0, 400.0]), Some(([235.0, 400.0], [-1.0, 0.0])));
        let (at, way) = at_edge([9000.0, 9000.0], view, FROM_EDGE).unwrap();
        assert!((at[1] - 774.0).abs() < 0.01 && at[0] < 1384.0 && way[0] > 0.0 && way[1] > 0.0, "{at:?} {way:?}");
        // (a view with no room at all has it in the middle)
        assert_eq!(at_edge([100.0, 5.0], [0.0, 0.0, 10.0, 10.0], FROM_EDGE).unwrap().0, [5.0, 5.0]);
    }
}
