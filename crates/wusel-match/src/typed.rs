// SPDX-License-Identifier: GPL-3.0-or-later

//! What somebody types into the line of the chat to have it done: `/help`, or the same with `!` as in
//! the original. None of it is ever sent as a line: what changes the match is an [`Order`](crate::Order)
//! of whoever types it, and all else happens on their own screen.

/// One of them.
#[derive(Clone, Debug, PartialEq)]
pub enum Typed {
    Help,
    /// Give up: everything falls, and who is left stands still.
    Lose,
    /// Nothing of oneself is left.
    Delete,
    /// Show the allies the place under the pointer.
    Ping,
    /// Ask the others whether they want to play with cheats from now on.
    Cheats,
    Win,
    /// So many seconds on, or back.
    Skip(i32),
    /// To this second of the match.
    SkipTo(u32),
    /// So many times as fast as usual.
    Speed(f32),
    /// The whole map.
    Sight(bool),
    /// Computer players: away with them, or whether they do something.
    Kill(Whom),
    Computers(Whom, bool),
    /// They attack whoever types it.
    AttackMe,
    /// It begins with `/`, and nobody knows it, or not like this.
    Unknown,
}

/// Which computer players.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whom {
    One(u8),
    All,
}

impl Whom {
    fn read(word: Option<&str>) -> Option<Whom> {
        match word? {
            "ais" | "ai" | "all" => Some(Whom::All),
            n => n.parse().ok().filter(|n| *n > 0).map(Whom::One),
        }
    }
}

/// `5m`, `90s`, `1h`, or only a number: minutes.
fn seconds(word: &str) -> Option<i32> {
    let (number, times) = match word.chars().last()? {
        's' => (&word[..word.len() - 1], 1),
        'm' => (&word[..word.len() - 1], 60),
        'h' => (&word[..word.len() - 1], 3600),
        _ => (word, 60),
    };
    let n: i32 = number.parse().ok()?;
    n.checked_mul(times).filter(|s| s.abs() <= 24 * 3600)
}

fn switch(word: Option<&str>) -> Option<bool> {
    match word {
        None | Some("1" | "on") => Some(true),
        Some("0" | "off") => Some(false),
        _ => None,
    }
}

impl Typed {
    /// `None`: it is a line for the others, or (with `!`) perhaps for the script of the map.
    pub fn read(line: &str) -> Option<Typed> {
        let line = line.trim();
        let slash = line.starts_with('/');
        let mut words = line.strip_prefix(['/', '!'])?.split_whitespace();
        let first = words.next().unwrap_or_default().to_lowercase();
        let rest: Vec<String> = words.map(str::to_lowercase).collect();
        let arg = rest.first().map(String::as_str);
        let found = match (first.as_str(), rest.len()) {
            ("help" | "?", 0) => Some(Typed::Help),
            ("ff" | "lose" | "surrender", 0) => Some(Typed::Lose),
            ("delete", 0) => Some(Typed::Delete),
            ("p" | "ping", 0) => Some(Typed::Ping),
            ("cheats", 0) => Some(Typed::Cheats),
            ("win", 0) => Some(Typed::Win),
            ("skip", 1) => arg.and_then(seconds).map(Typed::Skip),
            ("skipto", 1) => arg.and_then(seconds).and_then(|s| u32::try_from(s).ok()).map(Typed::SkipTo),
            ("gs", 1) => arg.and_then(|n| n.replace(',', ".").parse().ok()).filter(|n: &f32| n.is_finite() && *n > 0.0).map(Typed::Speed),
            ("sm", 0 | 1) => switch(arg).map(Typed::Sight),
            ("kill", 1) => Whom::read(arg).map(Typed::Kill),
            ("aioff", 0 | 1) => Whom::read(arg.or(Some("all"))).map(|w| Typed::Computers(w, false)),
            ("aion", 0 | 1) => Whom::read(arg.or(Some("all"))).map(|w| Typed::Computers(w, true)),
            ("attack", 1) if arg == Some("me") => Some(Typed::AttackMe),
            _ => None,
        };
        // (what begins with "/" never goes to others: a slip of the finger would tell them)
        found.or(slash.then_some(Typed::Unknown))
    }

    /// It stands among the cheats.
    pub fn is_cheat(&self) -> bool {
        !matches!(self, Typed::Help | Typed::Lose | Typed::Delete | Typed::Ping | Typed::Cheats | Typed::Unknown)
    }

    /// It does something in the match that only whoever has switched the cheats on can do. (To go on
    /// faster, or back, is not cheating by itself: that somebody plays on from there is.)
    pub fn needs_cheats(&self) -> bool {
        self.is_cheat() && !matches!(self, Typed::Skip(_) | Typed::SkipTo(_) | Typed::Speed(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_signs_mean_the_same() {
        let all = [
            ("help", Typed::Help),
            ("ff", Typed::Lose),
            ("lose", Typed::Lose),
            ("surrender", Typed::Lose),
            ("delete", Typed::Delete),
            ("p", Typed::Ping),
            ("ping", Typed::Ping),
            ("cheats", Typed::Cheats),
            ("win", Typed::Win),
            ("skip 5m", Typed::Skip(300)),
            ("skip -5m", Typed::Skip(-300)),
            ("skip 90s", Typed::Skip(90)),
            ("skipto 45", Typed::SkipTo(2700)),
            ("gs 0,5", Typed::Speed(0.5)),
            ("sm", Typed::Sight(true)),
            ("sm 0", Typed::Sight(false)),
            ("kill 3", Typed::Kill(Whom::One(3))),
            ("kill ais", Typed::Kill(Whom::All)),
            ("aioff 3", Typed::Computers(Whom::One(3), false)),
            ("aion", Typed::Computers(Whom::All, true)),
            ("attack me", Typed::AttackMe),
        ];
        for (word, typed) in all {
            for line in [format!("/{word}"), format!("!{word} "), format!(" /{}", word.to_uppercase())] {
                assert_eq!(Typed::read(&line), Some(typed.clone()), "{line}");
            }
        }
    }

    /// What nobody knows is told with "/", and with "!" it may be for the script.
    #[test]
    fn what_is_not_known() {
        for line in ["/", "/hello", "/skip", "/skip x", "/skip 99999999999m", "/skipto -5", "/kill 0", "/gs nan", "/gs -1", "/win now"] {
            assert_eq!(Typed::read(line), Some(Typed::Unknown), "{line}");
        }
        for line in ["!Goods.AddPileEx(1, 2, 3, 4)", "!incubation2", "! win?", "hello", "", "well/done"] {
            assert_eq!(Typed::read(line), None, "{line}");
        }
    }
}
