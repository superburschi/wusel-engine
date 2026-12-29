//! The numbers of a match (option `clock`), in Settlers IV in the upper right corner and in the other
//! games at the small map: in Settlers IV what the clock on the wall shows, how long it has lasted, how many pictures a second there are, in a
//! network match how long the way there and back takes, and a speed other than the usual one.

/// How the option counts.
const ALL: i32 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pulse {
    pub time: Option<String>,
    pub rate: Option<String>,
    pub delay: Option<String>,
    pub speed: Option<String>,
    /// What the clock on the wall shows: not among the [`Pulse::lines`], they have no room for it.
    pub hour: Option<String>,
}

impl Pulse {
    /// `speed`: the wanted one, and what the machine reaches if that is less.
    pub fn now(seconds: i64, delay: Option<u32>, speed: (f32, Option<f32>)) -> Pulse {
        let option = crate::options::value("clock");
        let hour = (option > 0).then(|| {
            let minutes = crate::dates::on_the_wall().rem_euclid(86_400) / 60;
            format!("{:02}:{:02}", minutes / 60, minutes % 60)
        });
        Pulse { hour, ..Pulse::of(option, seconds, crate::fps::rate(), delay, speed) }
    }

    fn of(option: i32, seconds: i64, rate: u32, delay: Option<u32>, (speed, reached): (f32, Option<f32>)) -> Pulse {
        Pulse {
            time: (option > 0).then(|| crate::ui::script::hms(seconds)),
            // (nothing has been counted yet: its place is there)
            rate: (option == ALL).then(|| if rate > 0 { format!("{rate} FPS") } else { "– FPS".into() }),
            delay: delay.filter(|_| option == ALL).map(|ms| format!("{ms} ms")),
            speed: (option > 0 && (speed - 1.0).abs() > 0.01).then(|| crate::pace::said(speed, reached)),
            hour: None,
        }
    }

    /// One number in each line, the widest first.
    pub fn lines(self) -> Vec<String> {
        [self.time, self.rate, self.delay, self.speed].into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written() {
        let lines = |option, seconds, rate, delay, speed| Pulse::of(option, seconds, rate, delay, (speed, None)).lines();
        assert!(lines(0, 60, 60, Some(40), 2.0).is_empty());
        assert_eq!(lines(1, 3723, 60, Some(40), 1.0), ["1:02:03"]);
        assert_eq!(lines(1, 5, 60, None, 0.5), ["0:00:05", "0.5×"]);
        assert_eq!(lines(2, 5, 60, Some(40), 2.0), ["0:00:05", "60 FPS", "40 ms", "2×"]);
        assert_eq!(lines(1, 5, 60, None, crate::pace::MOST), ["0:00:05", "∞×"]);
        assert_eq!(lines(2, 5, 0, None, 1.0), ["0:00:05", "– FPS"]);
    }
}
