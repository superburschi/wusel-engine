// SPDX-License-Identifier: GPL-3.0-or-later

//! The page with the players (container 58): who they are, whose side they are on, and how strong
//! a computer player is (one to three steps, option `players_page`). Whom one writes to is chosen where one writes
//! (`news`). Places where nobody plays are not listed, here and in the statistics.

use super::plate::Look;
use super::{Extra, Ui, signs};
use crate::computers;
use crate::session::Session;
use wusel_game::game::Game;

pub(super) const PAGE: usize = 58;
/// The page of the game among the settings, and its line for the level.
const GAME: usize = 38;
#[cfg(test)]
const LEVEL: u16 = 1142;
const ROWS: u16 = super::leaves::ROWS as u16;
/// The first controls of the columns, and where they stand (x, y in the row, width, height).
const NAMES: u16 = 570;
const TICKS: u16 = 579;
const COLOURS: u16 = 590;
const KINDS: u16 = 598;
const COLUMNS: [(u16, [u16; 4]); 4] =
    [(NAMES, [74, 0, 120, 20]), (TICKS, [12, 1, 20, 20]), (COLOURS, [33, 0, 20, 20]), (KINDS, [53, 0, 20, 20])];
/// What the original has there for whom one writes to: everybody, the allies, the enemies, and a line below them.
pub(super) const WRITES: [u16; 4] = [587, 588, 589, 578];
/// From one row to the next, and the first one: below how hard it is, or without that.
const STEP: u16 = 30;
const FIRST: [u16; 2] = [46, 16];

/// The signs of a computer and of a person, whose line is good.
const COMPUTER: u16 = 321;
const PERSON: u16 = 318;

/// A computer player.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rival {
    /// How strong it is among its own, from 1 to 3; 0 if all of them are alike.
    pub step: u8,
    /// With its level in words.
    pub name: String,
    /// Only the level, if there are several.
    pub level: Option<String>,
}

/// What the match knows of a place that the rules of Settlers IV do not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seat {
    pub plays: bool,
    pub computer: Option<Rival>,
}

/// All of them.
pub fn seats(session: &Session) -> Vec<Seat> {
    let m = session.running();
    let seat = |p: u8| Seat {
        plays: m.plays(p),
        computer: m.computer(p).map(|c| Rival { step: c.step().unwrap_or(0), name: computers::name(&c), level: computers::of_level(&c) }),
    };
    (1..=m.players()).map(seat).collect()
}

impl Ui {
    /// A page is open that has to know who plays.
    pub fn lists_people(&self) -> bool {
        [PAGE, GAME, 28, 75].into_iter().any(|page| self.is_open(page))
    }

    /// The level of the computer players as the page of the game says it: the original's setting
    /// is about missions only. None: they are not alike, or there are none.
    pub(super) fn common_level(&self) -> Option<String> {
        let mut all = self.seats.iter().filter(|s| s.plays).filter_map(|s| s.computer.as_ref()).map(|c| c.level.as_deref());
        let first = all.next()??;
        let mut letters = first.chars();
        let begin = letters.next()?;
        all.all(|l| l == Some(first)).then(|| begin.to_uppercase().chain(letters).collect())
    }

    /// How hard it is, in words: the level of the mission, or that of all computer players; `None`: they are not
    /// alike, or there are none.
    pub(super) fn level_words(&self) -> Option<String> {
        let of_game = |level: u8| self.text_id(if level != 0 { 891 } else { 889 });
        match self.mission_level {
            Some(level) => Some(of_game(level)),
            None if crate::options::on("players_page") => self.common_level(),
            None => Some(of_game(crate::settings::now().difficulty)),
        }
    }

    /// The places (from 0) where somebody plays.
    pub(super) fn seated(&self, g: &Game) -> Vec<usize> {
        let slots = &g.script.setup.slots;
        // (old savegames do not say)
        let plays = |at: &usize| match self.seats.get(*at) {
            Some(s) => s.plays,
            None => slots.is_empty() || slots.get(*at).is_some_and(|s| s.kind != 0),
        };
        (0..g.players.len()).filter(plays).collect()
    }

    pub(super) fn fill_people(&mut self, g: &Game) {
        let me = self.player;
        let better = crate::options::on("players_page");
        let first = self.leaf(PAGE, self.seated.len(), &[]);
        let rows: Vec<usize> = self.seated.iter().skip(first).take(usize::from(ROWS)).copied().collect();
        // (the game has pictures in eight colours: those of the statistics' page)
        let listed = self.worn.listed(rows.iter().map(|p| *p as u8));
        for id in WRITES {
            self.set_hidden(PAGE, id, true);
        }
        let page = self.container(PAGE).map_or((0.0, 0.0), |c| (f32::from(c.x), f32::from(c.y)));
        let (first, step) = if self.is_modern() {
            self.plan_match(rows.len());
            (self.modern.plan.players, super::modern::STEP)
        } else {
            let level = self.level_words();
            if let Some(level) = &level {
                let words = format!("{}: {level}", self.text_id(888));
                self.extras.push(Extra { center: true, font: 11, ..Extra::label([page.0 + 11.0, page.1 + 10.0, 184.0, 20.0], words) });
                self.extras.push(Extra { look: Look::Line, ..Extra::label([page.0 + 11.0, page.1 + 34.0, 184.0, 4.0], "") });
            }
            (Some(FIRST[usize::from(level.is_none())]), STEP)
        };
        let Some(first) = first else { return };
        for i in 0..ROWS {
            let y = first + step * i;
            for (id, [x, down, w, h]) in COLUMNS {
                self.place(PAGE, id + i, [x, y + down, w, h]);
                self.set_hidden(PAGE, id + i, usize::from(i) >= rows.len());
            }
            let Some(&at) = rows.get(usize::from(i)) else { continue };
            let p = at as u8 + 1;
            let seat = self.seats.get(at).cloned().unwrap_or_default();
            let ai = seat.computer.is_some() || g.ai.players.get(at).is_some_and(|a| a.level > 0);
            // (the sign beside it says that it is a computer)
            let named = g.script.setup.names.get(at).is_some_and(|n| !n.is_empty());
            let name = match self.ai_names.get(at).filter(|n| ai && !named && !n.is_empty()) {
                Some(n) => n.clone(),
                None => self.player_name(g, p),
            };
            self.set_text(PAGE, NAMES + i, name);
            let foe = g.alliance(p) != g.alliance(me);
            let color = listed.get(usize::from(i)).copied().unwrap_or(0) as u16;
            if let Some(k) = self.ctl(PAGE, NAMES + i) {
                k.font = Some(if foe { 13 } else { 11 });
            }
            if let Some(k) = self.ctl(PAGE, COLOURS + i) {
                k.image = Some((505 + color, 0));
            }
            if let Some(k) = self.ctl(PAGE, KINDS + i) {
                k.image = Some((if ai { COMPUTER } else { PERSON }, 0));
            }
            self.set_hidden(PAGE, TICKS + i, true);
            // (where the original has the tick for those who read what one writes)
            if let Some(c) = seat.computer.filter(|c| better && c.step > 0) {
                let [x, down, w, h] = COLUMNS[1].1.map(f32::from);
                let place = [page.0 + x, page.1 + f32::from(y) + down, w, h];
                self.extras.push(Extra { look: Look::Level(c.step), tip: Some(c.name), ..Extra::label(place, "") });
            }
        }
    }
}

/// The colours of the levels: those of the menus.
pub(super) fn colour(step: u8) -> [u8; 3] {
    [signs::EASY, signs::FAIR, signs::HARD][usize::from(step.clamp(1, 3)) - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Closed places are not listed, the steps are there, and nothing to choose for whom one writes
    /// (with the installed game only).
    #[test]
    fn only_who_plays_and_how_strong() {
        let Some(dir) = wusel_formats::install::find() else { return };
        let all = std::fs::read_dir(dir.join("Map/Multiplayer")).into_iter().flatten().flatten().map(|e| e.path());
        let large = all.filter_map(|p| wusel_formats::map::MapFile::open(&p).ok()).find(|m| m.general().is_ok_and(|g| g.player_count == 8));
        let Some(map) = large else { return };
        let rules = std::sync::Arc::new(wusel_game::rules::Rules::load(&dir, false).unwrap());
        let g = Game::from_map(&map, rules).unwrap();
        let mut ui = Ui::new(&dir, 0, g.rules().names()).unwrap();
        crate::options::EVERY.set(Some(1));
        let rival = |step| Seat { plays: true, computer: Some(Rival { step, name: format!("level {step}"), level: Some(format!("level {step}")) }) };
        let me = Seat { plays: true, ..Seat::default() };
        let look = |ui: &mut Ui, seats: Vec<Seat>| {
            ui.seats = seats;
            ui.open_tab(5, 2);
            for _ in 0..2 {
                ui.update(&g, 1, &crate::audio::Settings::default());
            }
            let shown = |ui: &Ui, id: u16| !ui.ctl_ref(PAGE, id).is_some_and(|k| k.hidden);
            let rows = (0..ROWS).filter(|i| shown(ui, NAMES + i)).count();
            let ticks = (0..ROWS).filter(|i| shown(ui, TICKS + i)).count();
            let steps: Vec<u8> = ui.extras.iter().filter_map(|e| if let Look::Level(n) = e.look { Some(n) } else { None }).collect();
            (rows, ticks, steps, WRITES.into_iter().any(|id| shown(ui, id)))
        };
        let empty = Seat::default();
        let alone = vec![me.clone(), rival(1), rival(2), rival(3), empty.clone(), empty.clone(), empty.clone(), empty.clone()];
        assert_eq!(look(&mut ui, alone.clone()), (4, 0, vec![1, 2, 3], false));
        // an empty place in the middle leaves no gap
        let with = vec![me.clone(), empty.clone(), me.clone(), empty.clone(), rival(2), me.clone(), empty.clone(), empty.clone()];
        assert_eq!(look(&mut ui, with), (4, 0, vec![2], false));
        // the page of the game names the level only if all have the same
        let level = |ui: &mut Ui, seats: Vec<Seat>| {
            ui.seats = seats;
            ui.open_tab(4, 2);
            ui.update(&g, 1, &crate::audio::Settings::default());
            ui.ctl_ref(GAME, LEVEL).filter(|k| !k.hidden).and_then(|k| k.text.clone())
        };
        assert_eq!(level(&mut ui, vec![me.clone(), rival(2), rival(2)]).as_deref(), Some("Level 2"));
        assert_eq!(level(&mut ui, vec![me.clone(), rival(1), rival(2)]), None);
        assert_eq!(level(&mut ui, vec![me.clone()]), None);
        // as the original has it
        crate::options::EVERY.set(Some(0));
        assert_eq!(level(&mut ui, vec![me.clone(), rival(1), rival(2)]), None, "how hard it is stands beside the players");
        assert_eq!(look(&mut ui, alone), (4, 0, vec![], false));
        let level = ui.level_words().unwrap();
        assert!(ui.extras.iter().any(|e| e.text.ends_with(&level)));
        // there is no task: no tab for it, and its key shows who plays; a task has one
        assert!(!ui.has_task_tab());
        ui.open_tab(4, 0);
        assert!(ui.open_tab(5, 1).is_some() && ui.is_open(PAGE));
        ui.script.briefing = Some((String::new(), "Hold the pass.".into()));
        ui.name_match_buttons();
        assert!(ui.has_task_tab() && ui.open_tab(5, 1).is_some() && ui.is_open(35));
        assert!(ui.open_tab(5, 2).is_some() && ui.is_open(PAGE));
        crate::options::EVERY.set(None);
    }

    /// Three levels: three colours that are neither the red of an enemy's name nor each other's.
    #[test]
    fn levels_have_colours_of_their_own() {
        let far = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).map(|(a, b)| i32::from(a.abs_diff(b))).sum::<i32>();
        let all = [1, 2, 3].map(colour);
        for (i, a) in all.iter().enumerate() {
            assert!(all[i + 1..].iter().all(|b| far(*a, *b) > 60) && far(*a, [254, 0, 0]) > 60, "{a:?}");
        }
    }
}
