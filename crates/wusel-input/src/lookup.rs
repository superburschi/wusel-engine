// SPDX-License-Identifier: GPL-3.0-or-later

//! What somebody in a match asked about with the button "?" or its key. The view of each game
//! fills it in with its own words; the client makes one page of it, the same for all games.

/// Something on the screen that can be pressed, or that tells something.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    /// Where, in pixels of the window: x, y, width and height. Nothing there: only words.
    pub at: [f32; 4],
    pub name: String,
    /// What it does, if the name does not say it.
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    /// Counted from 1; `None`: somebody who watches.
    pub player: Option<u8>,
    /// Of the window (x, y, width and height), theirs who asked.
    pub area: [u32; 4],
    /// The name of the window or page that is open there, if one is.
    pub open: String,
    /// What is on the screen now, in the order of reading; first what they point at.
    pub seen: Vec<Seen>,
    /// They pointed at the first of [`Self::seen`].
    pub pointed: bool,
    /// The name of a building's kind in the rules, if its window is open.
    pub house: Option<String>,
    /// What the match asks of the player: titles (or nothing) and texts.
    pub goal: Vec<(String, String)>,
    /// That is a goal of its own, as in a mission: not the one that every match has.
    pub own_goal: bool,
}

impl Asked {
    /// Something in a view that begins at `area` and is drawn `scale` times as large as it
    /// counts. What has no name is left out, and so is what was named already.
    pub fn see(&mut self, [x, y, w, h]: [f32; 4], scale: f32, name: &str, note: &str) {
        let name = name.trim();
        if name.is_empty() || self.seen.iter().any(|s| s.name == name && s.note == note) {
            return;
        }
        let (left, top) = (self.area[0] as f32, self.area[1] as f32);
        let at = [left + x * scale, top + y * scale, w * scale, h * scale];
        self.seen.push(Seen { at, name: name.into(), note: note.trim().into() });
    }

    /// What the pointer is on (a place in the window) comes first: that is what they ask about.
    /// Of things that lie on each other it is the smallest.
    pub fn point(&mut self, (x, y): (f32, f32)) {
        let on = |s: &Seen| x >= s.at[0] && y >= s.at[1] && x < s.at[0] + s.at[2] && y < s.at[1] + s.at[3];
        let size = |s: &Seen| s.at[2] * s.at[3];
        let under = self.seen.iter().enumerate().filter(|(_, s)| on(s)).min_by(|a, b| size(a.1).total_cmp(&size(b.1)));
        if let Some(n) = under.map(|u| u.0) {
            self.seen[..=n].rotate_right(1);
            self.pointed = true;
        }
    }

    /// Only words.
    pub fn say(&mut self, name: &str, note: &str) {
        self.see([0.0; 4], 1.0, name, note);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_those_of_the_window() {
        let mut a = Asked { area: [100, 50, 800, 600], ..Asked::default() };
        a.see([10.0, 20.0, 32.0, 32.0], 2.0, " Map ", "");
        a.see([60.0, 20.0, 32.0, 32.0], 2.0, "Map", "");
        a.see([60.0, 20.0, 32.0, 32.0], 2.0, "", "nameless");
        assert_eq!(a.seen, [Seen { at: [120.0, 90.0, 64.0, 64.0], name: "Map".into(), note: String::new() }]);
    }

    #[test]
    fn what_is_pointed_at_comes_first() {
        let mut a = Asked { area: [100, 50, 800, 600], ..Asked::default() };
        a.say("Goal", "");
        a.see([0.0, 0.0, 200.0, 200.0], 2.0, "Page", "");
        a.see([10.0, 20.0, 32.0, 32.0], 2.0, "Map", "");
        a.point((5.0, 5.0));
        assert!(!a.pointed && a.seen[0].name == "Goal");
        a.point((130.0, 100.0));
        let names: Vec<&str> = a.seen.iter().map(|s| &*s.name).collect();
        assert!(a.pointed && names == ["Map", "Goal", "Page"]);
    }
}
