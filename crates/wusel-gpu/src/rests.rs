// SPDX-License-Identifier: GPL-3.0-or-later

//! When the name of a thing comes up at the pointer: as soon as that rests on it, as in other
//! programs. Whoever moves over many buttons sees none. While one is there, that of the next thing
//! comes almost at once.

/// Seconds until it comes up …
const FIRST: f64 = 0.7;
/// … and on the next thing, if one was there just before.
const NEXT: f64 = 0.1;
/// So long that counts as just before: from one button to the next there may be a gap.
const GAP: f64 = 0.3;
/// So far a hand moves the pointer that holds it still, in pixels.
const STILL: f32 = 3.0;

/// What the pointer is on, `K`, and since when it rests there.
#[derive(Clone, Debug)]
pub struct Rests<K> {
    on: Option<(K, (f32, f32), f64)>,
    shown: bool,
    /// Until then the next one comes sooner.
    soon: f64,
}

impl<K> Default for Rests<K> {
    fn default() -> Self {
        Self { on: None, shown: false, soon: f64::NEG_INFINITY }
    }
}

impl<K: PartialEq> Rests<K> {
    /// Once per frame: the pointer is on this, at this place, at this time in seconds.
    pub fn look(&mut self, on: Option<K>, at: (f32, f32), now: f64) {
        if self.shown {
            self.soon = now + GAP;
        }
        let Some(on) = on else {
            (self.on, self.shown) = (None, false);
            return;
        };
        match &mut self.on {
            Some((old, place, since)) if *old == on => {
                if !self.shown && (at.0 - place.0).hypot(at.1 - place.1) > STILL {
                    (*place, *since) = (at, now);
                }
            }
            _ => {
                let begun = if now < self.soon { now - FIRST + NEXT } else { now };
                (self.on, self.shown) = (Some((on, at, begun)), false);
            }
        }
        self.shown |= self.on.as_ref().is_some_and(|o| now - o.2 >= FIRST);
    }

    /// The name of this one is to be seen.
    pub fn shows(&self, what: &K) -> bool {
        self.shown && self.on.as_ref().is_some_and(|o| o.0 == *what)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_comes_when_the_pointer_rests() {
        let mut r = Rests::default();
        r.look(Some(1), (5.0, 5.0), 10.0);
        r.look(Some(1), (6.0, 5.0), 10.6);
        assert!(!r.shows(&1));
        r.look(Some(1), (6.0, 6.0), 10.75);
        assert!(r.shows(&1) && !r.shows(&2));
        // it stays while the pointer goes on over the same thing
        r.look(Some(1), (60.0, 6.0), 10.8);
        assert!(r.shows(&1));
        // the next one comes almost at once, also over a gap
        r.look(None, (0.0, 0.0), 10.9);
        r.look(Some(2), (80.0, 6.0), 11.0);
        assert!(!r.shows(&2));
        r.look(Some(2), (80.0, 6.0), 11.15);
        assert!(r.shows(&2));
        // and later one has to wait again
        r.look(None, (0.0, 0.0), 12.0);
        r.look(Some(1), (5.0, 5.0), 13.0);
        r.look(Some(1), (5.0, 5.0), 13.5);
        assert!(!r.shows(&1));
    }

    #[test]
    fn whoever_moves_on_sees_none() {
        let mut r = Rests::default();
        for step in 0..100 {
            r.look(Some(1), (step as f32 * 5.0, 0.0), f64::from(step) * 0.1);
            assert!(!r.shows(&1), "{step}");
        }
        r.look(Some(1), (495.0, 0.0), 10.7);
        assert!(r.shows(&1));
    }
}
