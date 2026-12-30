// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the ticks of a game are. It is said as how many make a second: in Settlers IV that is 14, and no whole
//! number of milliseconds makes a tick then. Whatever turns ticks into time or time into ticks asks here, so a minute
//! is a minute everywhere. The rules get whole numbers only, the same on every machine.

/// So many ticks are a second at normal speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beat(u32);

impl Beat {
    pub const fn new(per_second: u32) -> Self {
        assert!(per_second > 0);
        Self(per_second)
    }

    pub const fn per_second(self) -> u32 {
        self.0
    }

    /// Ticks of so many minutes.
    pub const fn minutes(self, n: u32) -> u32 {
        n.saturating_mul(60 * self.0)
    }

    /// Whole milliseconds that so many ticks take.
    pub fn ms(self, ticks: impl Into<u64>) -> u64 {
        ticks.into().saturating_mul(1000) / u64::from(self.0)
    }

    /// Whole seconds that so many ticks take.
    pub fn seconds(self, ticks: impl Into<u64>) -> u64 {
        ticks.into() / u64::from(self.0)
    }

    /// Ticks that are over after so many milliseconds.
    pub fn ticks(self, ms: impl Into<u64>) -> u32 {
        narrow(self.parts(ms) / 1000)
    }

    /// The first tick that does not come before so many milliseconds are over.
    pub fn ticks_up(self, ms: impl Into<u64>) -> u32 {
        narrow(self.parts(ms).div_ceil(1000))
    }

    /// The tick nearest to so many milliseconds.
    pub fn nearest(self, ms: impl Into<u64>) -> u32 {
        narrow(self.parts(ms).saturating_add(500) / 1000)
    }

    fn parts(self, ms: impl Into<u64>) -> u64 {
        ms.into().saturating_mul(self.0.into())
    }

    /// Milliseconds of a tick, for pictures and for the pace of a match. (Never for its rules: they have whole
    /// numbers.)
    pub fn length(self) -> f32 {
        1000.0 / self.0 as f32
    }
}

fn narrow(ticks: u64) -> u32 {
    u32::try_from(ticks).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_is_an_hour() {
        for (beat, hour) in [(Beat::new(14), 50_400u32), (Beat::new(20), 72_000)] {
            assert_eq!((beat.minutes(60), beat.ticks(3_600_000u32), beat.ticks_up(3_600_000u32)), (hour, hour, hour));
            assert_eq!((beat.seconds(hour), beat.seconds(hour - 1), beat.ms(hour)), (3600, 3599, 3_600_000));
        }
    }

    /// Time that was made of ticks leads back to them.
    #[test]
    fn there_and_back() {
        for beat in [14, 20, 40].map(Beat::new) {
            assert!((0..100_000u32).all(|t| beat.nearest(beat.ms(t)) == t && beat.ticks_up(beat.ms(t)) == t));
            assert_eq!((beat.ticks(0u32), beat.ticks_up(1u32), beat.ticks(u64::MAX)), (0, 1, u32::MAX));
        }
    }
}
