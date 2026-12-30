//! Minutes of the match ahead (F9, F12), for whoever plays alone: the match runs as fast as it can
//! to the moment it was sent to. Meanwhile the last picture stays, with a small sign that says how
//! many minutes are left; each minute that is over brings a new one. The window answers all the time.

use crate::upscale::Upscale;
use crate::{Running, advance_scene, draw_match, game_housekeeping, next_frame, platform, show};
use std::time::{Duration, Instant};
use winit::event_loop::ActiveEventLoop;
use wusel_game::beat::Beat;

pub(crate) const MINUTE: u64 = 60_000;
/// So long the match runs before the window looks again whether somebody wants something.
pub(crate) const SLICE: Duration = Duration::from_millis(25);
/// And where the pictures are slow, up to this.
const LONG: Duration = Duration::from_millis(250);
/// Where a minute takes long, there is a new picture this often.
const PICTURE: Duration = Duration::from_secs(1);
/// And in the other games, whose pointer is part of the picture.
pub(crate) const FEW: Duration = Duration::from_millis(100);

/// So long a match may run for a frame that comes `ms` after the last one: half of the time, if
/// pictures are that slow.
pub(crate) fn slice(ms: f32) -> Duration {
    Duration::from_millis((ms / 2.0) as u64).clamp(SLICE, LONG)
}

/// When a picture was done, and how long it took: a slow one must not take the match's time.
#[derive(Clone, Copy)]
pub(crate) struct Turn {
    done: Instant,
    took: Duration,
}

impl Turn {
    pub fn of(began: Instant) -> Self {
        Self { done: Instant::now(), took: began.elapsed() }
    }

    /// Since then the match has had `least`, and `times` as long as the picture.
    pub fn over(&self, least: Duration, times: u32) -> bool {
        self.done.elapsed() >= least.max(self.took * times)
    }
}

/// Where a match goes: so much time after the moment of the first press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ahead {
    from: u32,
    ms: u64,
}

impl Ahead {
    /// Somebody wants `ms` more than `old`, `now` being the match's tick.
    pub fn more(old: Option<Self>, now: u32, ms: u64) -> Self {
        let old = old.unwrap_or(Self { from: now, ms: 0 });
        Self { ms: old.ms.saturating_add(ms), ..old }
    }

    /// The tick it goes to.
    pub fn to(self, beat: Beat) -> u32 {
        self.from.saturating_add(beat.nearest(self.ms))
    }

    /// The minutes that are not over yet, and how much of the first of them is.
    pub fn left(self, now: u32, beat: Beat) -> (u32, f32) {
        let ticks = self.to(beat).saturating_sub(now);
        // (a minute is no whole number of ticks)
        let ms = beat.ms(ticks).saturating_sub(beat.ms(1u32) / 2);
        let minutes = ms.div_ceil(MINUTE).max(1);
        let rest = ms.saturating_sub((minutes - 1) * MINUTE);
        (u32::try_from(minutes).unwrap_or(u32::MAX), (1.0 - rest as f32 / MINUTE as f32).clamp(0.0, 1.0))
    }
}

/// The picture that stays while a match goes ahead.
pub(crate) struct Still {
    picture: Upscale,
    size: (u32, u32),
    minutes: u32,
    drawn: Turn,
    /// Not yet: `None`.
    shown: Option<Turn>,
    /// Where the pointer was then.
    pointer: (f64, f64),
}

/// The window's turn while a match goes ahead. False: it does not (any more), the usual picture
/// is due.
pub(crate) fn frame(r: &mut Running, el: &ActiveEventLoop) -> bool {
    let left = |r: &Running| r.scene.as_ref().and_then(|s| s.minutes_left());
    let Some((minutes, _)) = left(r) else {
        r.still = None;
        return false;
    };
    let size = (r.config.width, r.config.height);
    let due = r.still.as_ref().is_none_or(|s| {
        s.size != size || if s.minutes != minutes { s.drawn.over(Duration::ZERO, 1) } else { s.drawn.over(PICTURE, 4) }
    });
    let began = Instant::now();
    if due {
        platform::get().before_draw(r, el);
        if r.scene.is_none() {
            return true;
        }
        let mut picture = r.still.take().map_or_else(|| Upscale::new(&r.gpu, r.format), |s| s.picture);
        let view = picture.target(&r.gpu, size);
        draw_match(r, &view);
        r.still = Some(Still { picture, size, minutes, drawn: Turn::of(began), shown: None, pointer: r.mouse });
    }
    let moved = |s: &Still| s.shown.is_none_or(|t| s.pointer != r.mouse && t.over(Duration::ZERO, 1));
    if r.still.as_ref().is_some_and(moved) && let Some(frame) = next_frame(r) {
        if let Some(s) = r.still.as_ref() {
            s.picture.present(&r.gpu, &frame.view);
        }
        show(r, frame);
        if let Some(s) = r.still.as_mut() {
            // (the card may have finished the drawing only now)
            let turn = Turn::of(began);
            (s.shown, s.pointer) = (Some(turn), r.mouse);
            s.drawn = if due { turn } else { s.drawn };
        }
    }
    advance_scene(r, 0.0);
    r.last_frame = Instant::now();
    if game_housekeeping(r, el) || r.scene.is_none() {
        r.still = None;
        return true;
    }
    if left(r).is_none() {
        r.still = None;
        return false;
    }
    r.window.request_redraw();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use wusel_game::game::BEAT;

    /// However fast somebody presses, and whatever has passed between two presses.
    #[test]
    fn ten_presses_are_ten_minutes() {
        for beat in [14, 50, 10, 4].map(Beat::new) {
            let (mut now, mut ahead) = (12_345, None);
            for _ in 0..10 {
                ahead = Some(Ahead::more(ahead, now, MINUTE));
                now += 97;
            }
            let ticks = ahead.unwrap().to(beat) - 12_345;
            assert_eq!(ticks, beat.minutes(10), "{beat:?}");
        }
    }

    /// 840 ticks, as many as the original goes ahead.
    #[test]
    fn a_minute_of_settlers_iv() {
        let one = Ahead::more(None, 100, MINUTE);
        assert_eq!((one.to(BEAT), one.left(100, BEAT).0), (940, 1));
        let ten = (1..10).fold(one, |all, n| Ahead::more(Some(all), 100 + 50 * n, MINUTE));
        assert_eq!((ten.to(BEAT), ten.left(100, BEAT).0), (8500, 10));
    }

    #[test]
    fn slow_pictures_leave_time_for_the_match() {
        let [slow, quick] = [1000, 0].map(|ms| Turn { done: Instant::now(), took: Duration::from_millis(ms) });
        assert!(!slow.over(Duration::ZERO, 1) && quick.over(Duration::ZERO, 4) && !quick.over(PICTURE, 4));
        assert_eq!([0.0, 16.0, 120.0, 9000.0].map(|ms| slice(ms).as_millis()), [25, 25, 60, 250]);
    }

    #[test]
    fn the_sign_counts_minutes_that_are_not_over() {
        let ahead = Ahead::more(Some(Ahead::more(None, 100, MINUTE)), 100, 2 * MINUTE);
        assert_eq!(ahead.left(100, BEAT).0, 3);
        let minute = Ahead::more(None, 100, MINUTE).to(BEAT);
        assert_eq!(ahead.left(minute - 10, BEAT).0, 3);
        assert_eq!(ahead.left(minute + 1, BEAT).0, 2);
        assert_eq!(ahead.left(ahead.to(BEAT) - 1, BEAT).0, 1);
        let half = ahead.left(100 + 420, BEAT).1;
        assert!((0.45..0.55).contains(&half), "{half}");
    }
}
