// SPDX-License-Identifier: GPL-3.0-or-later

//! What the departments tell each other. Nobody gives orders to anybody else: whoever cannot go on
//! says so here, and whoever can do something about it reads it.

use serde::{Deserialize, Serialize};

/// What somebody has to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum News {
    /// There is no place for this building in the land.
    NoPlace(u16),
    /// Nobody can work in it: this tool is missing.
    NoTool(u16, u8),
    /// Too few people carry.
    FewCarriers,
    /// Whatever is being built here goes before everything else.
    Hurry(wusel_game::grid::Pos),
    /// Nothing is left for a house of this kind to fetch.
    UsedUp(u16),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Note {
    pub news: News,
    /// It is forgotten after this tick, unless somebody says it again.
    pub until: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Board(Vec<Note>);

impl Board {
    pub fn say(&mut self, news: News, until: u32) {
        match self.0.iter_mut().find(|n| n.news == news) {
            Some(n) => n.until = n.until.max(until),
            None => self.0.push(Note { news, until }),
        }
    }

    pub fn has(&self, news: News) -> bool {
        self.0.iter().any(|n| n.news == news)
    }

    pub fn notes(&self) -> impl Iterator<Item = &Note> {
        self.0.iter()
    }

    pub fn forget(&mut self, tick: u32) {
        self.0.retain(|n| n.until > tick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn news_are_told_once_and_forgotten() {
        let mut b = Board::default();
        b.say(News::NoPlace(11), 10);
        b.say(News::NoPlace(11), 20);
        assert_eq!(b.notes().count(), 1);
        b.forget(15);
        assert!(b.has(News::NoPlace(11)));
        b.forget(20);
        assert!(!b.has(News::NoPlace(11)));
    }
}
