// SPDX-License-Identifier: GPL-3.0-or-later

//! Missions that go wrong in the original, put right (`Tweaks::small_repairs`). What goes wrong in them, and what
//! helps, was found and described by UltimateSpinDash.
//!
//! The scripts themselves stay as they are: here is only what the game does with some of them. For everybody: no
//! soldiers and ships come for a beaten player any more once the match is decided, and a land has been looked at
//! enough when nobody hostile is left on it.

use crate::entity::Kind;
use crate::game::Game;
use crate::grid::Pos;
use crate::script::ScriptOutput;
use crate::world::flag;

/// A place of a mission that nobody is told about.
struct Mark {
    at: Pos,
    radius: i32,
    effect: i32,
}

/// What is different in a mission, by the name of its script.
struct Mission {
    script: &'static str,
    /// A beaten player gets nothing more, though the others still fight. (Its ships would lie about at the edge of
    /// the map, in everybody's way.)
    beaten_get_nothing: bool,
    /// No more soldiers for whoever has so many around the place where they land.
    crowd: usize,
    /// So many of the last players only belong to the story: they are not in the statistics.
    story: u8,
    /// Its script says when it is won, but never asks for it.
    asks: bool,
    marks: &'static [Mark],
    /// What stands somewhere is another object when it is won: place, before, after.
    wins: Option<(Pos, u16, u16)>,
}

const USUAL: Mission = Mission { script: "", beaten_get_nothing: false, crowd: usize::MAX, story: 0, asks: false, marks: &[], wins: None };

/// So many soldiers have no room to walk on a spit of land.
const CROWD: usize = 60;
/// What counts as "around the place".
const NEAR: i32 = 24;
/// `EFFECT_MAGIC_PILE02`: here it is; `EFFECT_MAGIC_PILE03`: better not.
const HERE: i32 = 52;
const NOT_HERE: i32 = 53;
/// The marks are drawn anew every so many ticks, one of so many parts of the circle at a time.
const PARTS: u32 = 4;
const AGAIN: u32 = 8;

const MISSIONS: [Mission; 7] = [
    Mission { script: "viking01", crowd: CROWD, ..USUAL },
    Mission { script: "md_viking4", crowd: CROWD, ..USUAL },
    Mission { script: "dark08", story: 1, ..USUAL },
    Mission { script: "dark09", beaten_get_nothing: true, ..USUAL },
    Mission {
        script: "md_roman2",
        story: 1,
        marks: &[Mark { at: Pos::new(105, 130), radius: 55, effect: HERE }, Mark { at: Pos::new(450, 293), radius: 32, effect: NOT_HERE }],
        ..USUAL
    },
    // (the horse is ready)
    Mission { script: "ao_roman3", wins: Some((Pos::new(438, 555), 117, 118)), ..USUAL },
    Mission { script: "bahlum-kuk", asks: true, ..USUAL },
];

/// The mission a script belongs to: `Script/viking01.txt`.
fn mission(script: &str) -> Option<&'static Mission> {
    let file = script.rsplit(['/', '\\']).next()?;
    let stem = file.rsplit_once('.').map_or(file, |f| f.0);
    MISSIONS.iter().find(|m| m.script.eq_ignore_ascii_case(stem))
}

impl Game {
    fn mended(&self) -> Option<&'static Mission> {
        mission(&self.script.setup.script_name).filter(|_| self.tweaks.small_repairs)
    }

    /// The script wants to give a player ships or people that do no good any more.
    pub(crate) fn comes_too_late(&self, player: u8) -> bool {
        let decided = self.mil.winner.is_some() && self.script.is_computer(player.into());
        self.tweaks.small_repairs && self.defeated(player) && (decided || self.mended().is_some_and(|m| m.beaten_get_nothing))
    }

    /// The same with soldiers, where a crowd of them already stands.
    pub(crate) fn no_room_to_land(&self, player: u8, at: Pos) -> bool {
        let Some(m) = self.mended().filter(|m| m.crowd < usize::MAX) else { return false };
        let soldier = |e: &&crate::entity::Entity| e.alive && e.owner == player && matches!(&e.kind, Kind::Settler(s) if crate::military::is_unit(s.stype)) && e.pos.dist(at) <= NEAR;
        self.entities.of(player).filter(soldier).count() >= m.crowd
    }

    /// Nobody hostile to the people who play is left.
    pub(crate) fn nobody_to_find(&self) -> bool {
        let used = || (1..=self.script.players() as i32).filter(|&p| self.script.used(p));
        let ours: Vec<u8> = used().filter(|&p| !self.script.is_computer(p)).map(|p| self.alliance(p as u8)).collect();
        let mut others = used().filter(|&p| !ours.contains(&self.alliance(p as u8))).peekable();
        self.tweaks.small_repairs && others.peek().is_some() && others.all(|p| self.has_lost(p))
    }

    /// The script says when the mission is won, and nobody asks it.
    pub(crate) fn asks_by_itself(&self) -> bool {
        self.mended().is_some_and(|m| m.asks)
    }

    /// With every tick of a mission: who is not in its statistics, and the marks on its land.
    pub(crate) fn tend_mission(&mut self) {
        let Some(m) = self.mended() else { return };
        self.script.hidden_in_statistic = self.script.hidden_in_statistic.max(m.story);
        if m.marks.is_empty() || !self.tick.is_multiple_of(AGAIN) || self.mil.winner.is_some() {
            return;
        }
        // (other editions of the script draw their marks themselves)
        let draws = b"AddEffect";
        if self.script.setup.script.as_ref().is_some_and(|text| text.windows(draws.len()).any(|w| w == draws)) {
            return;
        }
        let part = (self.tick / AGAIN % PARTS) as usize;
        for mark in m.marks {
            for at in rim(mark.at, mark.radius).into_iter().skip(part).step_by(PARTS as usize).filter(|p| self.world.inside(*p)) {
                self.script.outbox.push(ScriptOutput::Effect { effect: mark.effect, sound: -1, x: at.x, y: at.y, delay: 0 });
            }
        }
    }

    /// The mission is over, and somebody has won it.
    pub(crate) fn mission_won(&mut self, team: u8) {
        let ours = (1..=self.script.players() as i32).any(|p| self.script.used(p) && !self.script.is_computer(p) && self.alliance(p as u8) == team);
        let Some((at, before, after)) = self.mended().and_then(|m| m.wins).filter(|_| ours) else { return };
        if self.world.deco[self.world.idx(at)] == before && self.world.flag(at, flag::DECO) {
            self.remove_object(at);
            self.place_object(at, after);
        }
    }
}

/// Places around a circle of the map's own measure (a hexagon), a few steps apart.
fn rim(at: Pos, radius: i32) -> Vec<Pos> {
    const STEP: usize = 5;
    let corners = [(0, -1), (1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1)];
    let mut all = Vec::new();
    for (k, a) in corners.iter().enumerate() {
        let b = corners[(k + 1) % corners.len()];
        for s in (0..radius).step_by(STEP) {
            all.push(at.offset(a.0 * (radius - s) + b.0 * s, a.1 * (radius - s) + b.1 * s));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mission_is_known_by_its_script() {
        assert!(mission("Script/viking01.txt").is_some_and(|m| m.crowd == CROWD));
        assert!(mission("Script/MissionCD/Singleplayer/Bahlum-Kuk.txt").is_some_and(|m| m.asks));
        assert!(mission("Script/MD_ROMAN2.TXT").is_some_and(|m| m.marks.len() == 2));
        assert!(mission("viking02.map").is_none() && mission("map script").is_none() && mission("").is_none());
    }

    #[test]
    fn the_rim_is_as_far_as_the_script_measures() {
        for radius in [32, 55] {
            let at = Pos::new(200, 200);
            let all = rim(at, radius);
            assert!(all.len() > 30 && all.iter().all(|p| at.dist(*p) == radius), "{all:?}");
        }
    }
}
