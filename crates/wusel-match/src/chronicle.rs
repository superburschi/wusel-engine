// SPDX-License-Identifier: GPL-3.0-or-later

//! How everybody was doing in the course of a match: every number of [`crate::figures`], once a minute, for
//! the statistics. They are saved with the match, but no rule asks for them and they are never part
//! of a hash. With them: when somebody was out, or had won.

use crate::figures::{Figure, Now};
use crate::track::Track;
use crate::{Match, Part};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};
use wusel_game::{
    entity::Kind,
    game::{Game, PlayerState},
    ids::{good, settler},
    military::{warrior_type, wt},
};
use wusel_s2::{State as S2, data::{Good as S2Good, SOLDIERS}, statistics::Stat as S2Stat};
use wusel_s3::{
    kinds::{Arm, Good, MovableKind},
    state::State as S3,
};
use wusel_wl::{State as Wl, diary::{Count, Counts}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Number {
    /// Points of the map. A point of Settlers II counts nine in a match with
    /// Settlers IV: so much is under it.
    Land,
    Buildings,
    /// Everybody but the soldiers.
    Settlers,
    Soldiers,
    /// Made since the start, of all kinds.
    Goods,
    /// Gold made since the start; coins in Settlers II.
    Gold,
    /// Beaten soldiers of others.
    Beaten,
    /// How strong the soldiers are, as each game counts it: abroad and in percent in Settlers III
    /// and IV, all soldiers together in Settlers II and Widelands. 0 where games with different
    /// ways share a map.
    Strength,
    /// Made since the start.
    Weapons,
    /// Own soldiers lost; 0 where the game does not count them (Settlers I to III).
    Lost,
    /// So many swordsmen of the first level at 100 percent would be as strong abroad as all soldiers
    /// together are now, by their health, their blows and the strength of their player. Only in
    /// Settlers III and IV: 0 where another game is part of the match.
    Army,
}

impl Number {
    pub const ALL: [Number; 11] = [
        Number::Land,
        Number::Buildings,
        Number::Settlers,
        Number::Soldiers,
        Number::Goods,
        Number::Gold,
        Number::Beaten,
        Number::Strength,
        Number::Weapons,
        Number::Lost,
        Number::Army,
    ];

    /// How it is now, not what has come together since the start.
    pub fn is_level(self) -> bool {
        !matches!(self, Number::Goods | Number::Gold | Number::Beaten | Number::Weapons | Number::Lost)
    }

    /// Not known in saves before this format.
    fn since(self) -> u32 {
        match self {
            Number::Strength | Number::Weapons | Number::Lost => COMPLETE,
            Number::Army => ARMY,
            _ => 0,
        }
    }
}

/// What people do. Donkeys, ships and machines are not among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Carriers,
    /// Everybody with a trade, also who digs and builds.
    Workers,
    /// Geologists, pioneers, thieves, gardeners …
    Specialists,
    Priests,
    Swordsmen,
    Archers,
    /// Pikemen, leaders, and what only one tribe has.
    OtherSoldiers,
}

impl Work {
    pub const ALL: [Work; 7] = [
        Work::Carriers,
        Work::Workers,
        Work::Specialists,
        Work::Priests,
        Work::Swordsmen,
        Work::Archers,
        Work::OtherSoldiers,
    ];
}

/// By [`Work`].
pub type People = [u32; Work::ALL.len()];

/// By [`Number`].
pub type Sample = [u32; Number::ALL.len()];

/// Savegames know all numbers since this format, and when somebody was out.
pub(crate) const COMPLETE: u32 = 10;
/// … and how strong the soldiers are together since this one.
pub(crate) const ARMY: u32 = 12;
/// … and every number of [`crate::figures`], each minute of the match, since this one.
pub(crate) const FULL: u32 = 13;

/// Somebody was out of the match, or had won it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    /// Of the match. 0: before anybody wrote it down.
    pub second: u32,
    pub player: u8,
    pub won: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chronicle {
    /// Of a save before [`FULL`], until [`Chronicle::take_over`]: minutes between two samples, less
    /// one …
    skipped: u32,
    /// … and the minute, and everybody's numbers by player.
    samples: Vec<(u32, Vec<Sample>)>,
    /// As it happened, everybody once.
    ends: Vec<End>,
    /// In a match from a save before [`COMPLETE`]: the first minute with all numbers.
    late: u32,
    /// The same of a save before [`ARMY`].
    later: u32,
    /// The last minute that was written down.
    until: Option<u32>,
    /// By [`Figure::key`].
    kept: BTreeMap<String, Kept>,
}

/// One number of everybody.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Kept {
    /// Nobody knows it before this minute: the match is from an older version, or it goes on in a
    /// newer one that knows more numbers.
    since: u32,
    /// By player.
    players: Vec<Track>,
}

impl Kept {
    fn add(&mut self, minute: u32, values: impl ExactSizeIterator<Item = u32>) {
        if self.players.len() < values.len() {
            self.players.resize_with(values.len(), Track::default);
        }
        self.players.iter_mut().zip(values).for_each(|(t, v)| t.add(minute, v));
    }
}

impl Chronicle {
    pub fn ends(&self) -> &[End] {
        &self.ends
    }

    /// When the match was decided: with the first who won, or the last who was out. Only for a
    /// match that is decided; `None`: nobody knows.
    pub fn decided(&self) -> Option<u32> {
        let end = self.ends.iter().find(|e| e.won).or(self.ends.last())?;
        (end.second > 0).then_some(end.second)
    }

    pub(crate) fn wants(&self, minute: u32) -> bool {
        self.until.is_none_or(|last| last < minute)
    }

    pub(crate) fn add(&mut self, minute: u32, all: &[(&'static Figure, Now)]) {
        self.until = Some(minute);
        for (f, now) in all {
            // (no name is made for what is there already: that is once a minute for a hundred of them)
            if !self.kept.contains_key(f.key) {
                self.kept.insert(f.key.to_owned(), Kept { since: minute, ..Kept::default() });
            }
            if let Some(k) = self.kept.get_mut(f.key) {
                k.add(minute, now.iter().map(|v| v.unwrap_or(0)));
            }
        }
    }

    /// What a save before [`FULL`] had is kept like everything else from now on.
    fn take_over(&mut self) {
        let samples = std::mem::take(&mut self.samples);
        self.until = samples.last().map(|s| s.0).max(self.until);
        for n in Number::ALL {
            let from = match n.since() {
                0 => 0,
                ARMY => self.later,
                _ => self.late,
            };
            let mut known = samples.iter().filter(|s| s.0 >= from).peekable();
            let Some(first) = known.peek() else { continue };
            let mut kept = Kept { since: first.0, ..Kept::default() };
            known.for_each(|(minute, all)| kept.add(*minute, all.iter().map(|s| s[n as usize])));
            self.kept.insert(n.figure().key.to_owned(), kept);
        }
        self.skipped = 0;
    }

    /// The minute and the value of each change, oldest first; the first one is when it began to be
    /// known. Empty: it never was.
    pub fn changes(&self, player: u8, f: &Figure) -> Vec<(u32, u32)> {
        let track = |k: &Kept| {
            let changes = k.players.get(usize::from(player).checked_sub(1)?)?.changes();
            let mut all: Vec<_> = changes.collect();
            if all.first().is_none_or(|c| c.0 > k.since) {
                all.insert(0, (k.since, 0));
            }
            Some(all)
        };
        self.kept.get(f.key).and_then(track).unwrap_or_default()
    }

    /// The last minute that was written down.
    pub fn until(&self) -> Option<u32> {
        self.until
    }

    /// Every minute since it is known, and the number then, oldest first.
    pub fn curve(&self, player: u8, number: Number) -> impl Iterator<Item = (u32, u32)> {
        let changes = self.changes(player, number.figure());
        let end = self.until.map_or(0, |m| m + 1);
        let next: Vec<u32> = changes.iter().skip(1).map(|c| c.0).chain([end]).collect();
        changes.into_iter().zip(next).flat_map(|((from, value), to)| (from..to).map(move |m| (m, value)))
    }
}

impl Match {
    pub fn chronicle(&self) -> &Chronicle {
        &self.chronicle
    }

    /// How long it has been played, in its own time.
    pub fn seconds(&self) -> u64 {
        self.beat().seconds(self.tick())
    }

    /// Who is out or has won since the last time. `first`: it was so in an old save already,
    /// nobody knows since when.
    pub(crate) fn write_ends(&mut self, first: bool) {
        let second = if first { 0 } else { (self.seconds() as u32).max(1) };
        let known = |p: u8| self.chronicle.ends.iter().any(|e| e.player == p);
        let of = |player: u8| {
            let won = self.is_winner(player);
            (won || self.defeated(player)).then_some(End { second, player, won })
        };
        let new: Vec<End> = (1..=self.players()).filter(|p| self.plays(*p) && !known(*p)).filter_map(of).collect();
        if !new.is_empty() {
            Arc::make_mut(&mut self.chronicle).ends.extend(new);
        }
    }

    /// The rules or the goal of the match say so.
    pub fn is_winner(&self, player: u8) -> bool {
        let of_s4 = |g: &Game| g.winner().is_some_and(|w| w > 0 && w == g.alliance(player));
        self.won(player)
            || self.race().is_some_and(|r| r.winners.contains(&player))
            || match &self.part {
                Part::S4(g) => of_s4(g),
                Part::Mixed(m) => of_s4(&m.s4),
                _ => false,
            }
    }

    /// It comes from a save of this format: what that did not know begins now.
    pub(crate) fn begin_late(&mut self, format: u32) {
        let minute = (self.seconds() / 60) as u32 + 1;
        if format < ARMY {
            Arc::make_mut(&mut self.chronicle).later = minute;
        }
        if format < COMPLETE {
            Arc::make_mut(&mut self.chronicle).late = minute;
            self.write_ends(true);
        }
        if format < FULL {
            Arc::make_mut(&mut self.chronicle).take_over();
        }
    }

    /// How everybody is doing now, by player.
    pub fn samples(&self) -> Vec<Sample> {
        match &self.part {
            Part::S4(g) => of_s4(g),
            Part::S2(g) => of_s2(g),
            Part::S3(g) => of_s3(g),
            Part::Wl(g) => of_wl(g),
            Part::Mixed(m) => {
                let mut all = of_s4(&m.s4);
                let (s2, s3) = (m.s2().map(of_s2).unwrap_or_default(), m.s3().map(of_s3).unwrap_or_default());
                for (player, s) in (1u8..).zip(&mut all) {
                    let at = usize::from(player) - 1;
                    if m.plays_s2(player) {
                        *s = s2[at];
                        s[Number::Land as usize] *= 9;
                    } else if m.plays_s3(player) {
                        *s = s3[at];
                    }
                    s[Number::Strength as usize] = 0;
                    if m.s2().is_some() {
                        s[Number::Army as usize] = 0;
                    }
                }
                all
            }
        }
    }
}

/// What soldiers carry; powder and armour are none.
const WEAPONS_S4: [u8; 7] = [good::SWORD, good::BOW, good::BATTLEAXE, good::BLOWGUN, good::BACKPACKCATAPULT, good::SLING, good::FIRELANCE];

impl Match {
    /// What everybody's people do now, by player; empty for players of Settlers I and II and of
    /// Widelands, whose people are bound to their houses.
    pub fn people_by_work(&self) -> Vec<Option<People>> {
        let s4 = |g: &Game| people_of_s4(g).into_iter().map(Some).collect();
        let s3 = |g: &S3| people_of_s3(g).into_iter().map(Some).collect();
        match &self.part {
            Part::S4(g) => s4(g),
            Part::S3(g) => s3(g),
            Part::S2(_) | Part::Wl(_) => vec![None; usize::from(self.players())],
            Part::Mixed(m) => {
                let mut all: Vec<Option<People>> = s4(&m.s4);
                let of_s3: Vec<Option<People>> = m.s3().map(s3).unwrap_or_default();
                for (player, p) in (1u8..).zip(&mut all) {
                    if m.plays_s2(player) {
                        *p = None;
                    } else if m.plays_s3(player) {
                        *p = of_s3.get(usize::from(player) - 1).copied().flatten();
                    }
                }
                all
            }
        }
    }
}

/// How strong soldiers are together who have these health points times damage each: whoever has half as
/// many must be four times as good, for both the blows and the time they are dealt in are fewer.
#[derive(Default)]
struct Army {
    soldiers: f64,
}

impl Army {
    fn add(&mut self, health: i32, blow: i32) {
        self.soldiers += (f64::from(health.max(0)) * f64::from(blow.max(0))).sqrt();
    }

    /// In swordsmen like this one, for a strength in percent.
    fn as_many(&self, (health, blow): (i32, i32), strength: f64) -> u32 {
        let one = (f64::from(health.max(1)) * f64::from(blow.max(1))).sqrt();
        (self.soldiers * (strength.max(0.0) / 100.0).sqrt() / one).round() as u32
    }
}

fn armies_of_s4(g: &Game) -> Vec<u32> {
    let mut all: Vec<Army> = g.players.iter().map(|_| Army::default()).collect();
    for e in g.entities.iter().filter(|e| e.alive) {
        let (Kind::Settler(s), Some(a)) = (&e.kind, all.get_mut(usize::from(e.owner).wrapping_sub(1))) else { continue };
        if is_fighter(s.stype) && let Some((health, _)) = g.settler_hp(e.id) {
            a.add(health, g.base_damage(e.tribe, s.stype));
        }
    }
    let first = (g.max_hp(0, SWORDSMAN), g.base_damage(0, SWORDSMAN));
    (1u8..).zip(&all).map(|(p, a)| a.as_many(first, f64::from(g.offence(p)) * 100.0 / 256.0)).collect()
}

/// The Romans' swordsman of the first level, with whom all are compared.
const SWORDSMAN: u16 = 29;

fn is_fighter(stype: u16) -> bool {
    matches!(warrior_type(stype), wt::SWORD | wt::BOW | wt::SPECIAL | wt::LEADER)
}

/// How many soldiers of the first, the second and the third level somebody has.
pub type Levels = [u32; 3];

impl Match {
    /// By player; empty for those of the games whose soldiers have other ranks.
    pub fn soldiers_by_level(&self) -> Vec<Option<Levels>> {
        let s4 = |g: &Game| -> Vec<Option<Levels>> {
            let mut all = vec![Levels::default(); g.players.len()];
            for e in g.entities.iter().filter(|e| e.alive) {
                let (Kind::Settler(s), Some(l)) = (&e.kind, all.get_mut(usize::from(e.owner).wrapping_sub(1))) else { continue };
                if is_fighter(s.stype) {
                    l[usize::from(wusel_game::military::level(s.stype).clamp(1, 3)) - 1] += 1;
                }
            }
            all.into_iter().map(Some).collect()
        };
        let s3 = |g: &S3| -> Vec<Option<Levels>> {
            let mut all = vec![Levels::default(); g.players.len()];
            for m in g.movables.iter().filter(|m| m.kind.arm().is_some()) {
                if let Some(l) = all.get_mut(usize::from(m.player)) {
                    l[usize::from(m.kind.level()).min(2)] += 1;
                }
            }
            all.into_iter().map(Some).collect()
        };
        match &self.part {
            Part::S4(g) => s4(g),
            Part::S3(g) => s3(g),
            Part::S2(_) | Part::Wl(_) => vec![None; usize::from(self.players())],
            Part::Mixed(m) => {
                let (mut all, of_s3) = (s4(&m.s4), m.s3().map(s3).unwrap_or_default());
                for (player, l) in (1u8..).zip(&mut all) {
                    if m.plays_s2(player) {
                        *l = None;
                    } else if m.plays_s3(player) {
                        *l = of_s3.get(usize::from(player) - 1).copied().flatten();
                    }
                }
                all
            }
        }
    }
}

fn people_of_s4(g: &Game) -> Vec<People> {
    let mut all = vec![People::default(); g.players.len()];
    for e in g.entities.iter().filter(|e| e.alive) {
        let (Kind::Settler(s), Some(p)) = (&e.kind, all.get_mut(usize::from(e.owner).wrapping_sub(1))) else { continue };
        let work = match warrior_type(s.stype) {
            wt::NONE if s.stype == settler::CARRIER => Work::Carriers,
            wt::NONE | wt::DARK_WORKER => Work::Workers,
            wt::MISC => Work::Specialists,
            wt::PRIEST => Work::Priests,
            wt::SWORD => Work::Swordsmen,
            wt::BOW => Work::Archers,
            wt::SPECIAL | wt::LEADER => Work::OtherSoldiers,
            _ => continue,
        };
        p[work as usize] += 1;
    }
    all
}

fn people_of_s3(g: &S3) -> Vec<People> {
    let mut all = vec![People::default(); g.players.len()];
    for m in g.movables.iter() {
        let Some(p) = all.get_mut(usize::from(m.player)) else { continue };
        let work = match m.kind {
            MovableKind::Bearer => Work::Carriers,
            MovableKind::Geologist | MovableKind::Pioneer | MovableKind::Thief => Work::Specialists,
            MovableKind::Mage => Work::Priests,
            k if k.is_ship() || k.is_trader() || k.is_machine() => continue,
            k => match k.arm() {
                Some(Arm::Swordsman) => Work::Swordsmen,
                Some(Arm::Bowman) => Work::Archers,
                Some(Arm::Pikeman) => Work::OtherSoldiers,
                None => Work::Workers,
            },
        };
        p[work as usize] += 1;
    }
    all
}

fn of_s4(g: &Game) -> Vec<Sample> {
    let made = |p: &PlayerState| {
        let of = |good: u8| p.produced.get(usize::from(good)).copied().unwrap_or(0);
        let mut s = Sample::default();
        s[Number::Goods as usize] = p.produced.iter().sum();
        s[Number::Gold as usize] = of(good::GOLDBAR);
        s[Number::Weapons as usize] = WEAPONS_S4.into_iter().map(of).sum();
        s
    };
    let mut all: Vec<Sample> = g.players.iter().map(made).collect();
    let mut add = |player: u8, number: Number, n: u32| {
        if let Some(s) = all.get_mut(usize::from(player).wrapping_sub(1)) {
            s[number as usize] += n;
        }
    };
    let land = g.world.count(|n, land: &mut [u64; 256]| g.world.owner.part(n).iter().for_each(|o| land[usize::from(*o)] += 1));
    (1u8..=u8::MAX).for_each(|p| add(p, Number::Land, land[usize::from(p)] as u32));
    for (p, m) in (1u8..).zip(&g.mil.players) {
        add(p, Number::Beaten, m.kills);
        add(p, Number::Lost, m.losses);
        add(p, Number::Strength, (m.offence.max(0) * 100 / 256) as u32);
    }
    (1u8..).zip(armies_of_s4(g)).for_each(|(p, n)| add(p, Number::Army, n));
    for e in g.entities.iter().filter(|e| e.alive) {
        match &e.kind {
            Kind::Building(_) => add(e.owner, Number::Buildings, 1),
            Kind::Settler(_) if g.unit(e.id).is_some() => add(e.owner, Number::Soldiers, 1),
            Kind::Settler(_) => add(e.owner, Number::Settlers, 1),
            _ => {}
        }
    }
    all
}

fn of_s2(g: &S2) -> Vec<Sample> {
    let one = |p: &wusel_s2::player::Player| {
        let soldiers: u32 = SOLDIERS.iter().map(|s| p.stock.people[*s]).sum();
        let people: u32 = p.stock.people.iter().sum();
        let now = |s: S2Stat| p.statistics.current[s].max(0) as u32;
        [
            now(S2Stat::Country),
            now(S2Stat::Buildings),
            people - soldiers,
            soldiers,
            p.statistics.made,
            now(S2Stat::Gold),
            now(S2Stat::Vanquished),
            now(S2Stat::Military),
            p.statistics.made_of[S2Good::Sword] + p.statistics.made_of[S2Good::ShieldRomans],
            0,
            0,
        ]
    };
    g.players.iter().map(one).collect()
}

fn of_s3(g: &S3) -> Vec<Sample> {
    let Some(r) = g.read() else { return Vec::new() };
    let mut armies: Vec<Army> = g.players.iter().map(|_| Army::default()).collect();
    for m in g.movables.iter().filter(|m| m.kind.arm().is_some()) {
        if let Some(a) = armies.get_mut(usize::from(m.player)) {
            a.add(m.health, m.kind.strength());
        }
    }
    let first = (MovableKind::Swordsman1.health(), MovableKind::Swordsman1.strength());
    let of = |(player, (s, p)): (u8, (wusel_s3::history::Sample, &wusel_s3::player::Player))| {
        let made = |good: Good| p.statistics.produced.get(good.index()).copied().unwrap_or(0);
        let goods = p.statistics.produced.iter().sum();
        let weapons = Good::ALL_WEAPONS.into_iter().filter(|w| *w != Good::MedicBag).map(made).sum();
        let strength = if p.playing { r.combat_strength(player, false).max(0) as u32 / 10 } else { 0 };
        let army = armies[usize::from(player)].as_many(first, f64::from(strength));
        [s.land, s.buildings, s.settlers, s.soldiers, goods, made(Good::Gold), s.kills, strength, weapons, 0, army]
    };
    (0u8..).zip(r.samples().into_iter().zip(&g.players)).map(of).collect()
}

fn of_wl(g: &Wl) -> Vec<Sample> {
    let gold = g.data.wares.iter().position(|w| w.object.name == "gold").unwrap_or(usize::MAX);
    let of = |((c, [workers, soldiers]), p): ((Counts, [u32; 2]), &wusel_wl::player::Player)| {
        let goods = p.produced.iter().sum();
        let gold = p.produced.get(gold).copied().unwrap_or(0);
        let now = |n: Count| c[n as usize];
        // (its weapons come in too many parts and kinds to be one number)
        [now(Count::Land), now(Count::Buildings), workers, soldiers, goods, gold, p.counts.killed, now(Count::Military), 0, p.counts.lost, 0]
    };
    // (the first one is nobody)
    g.counts().into_iter().zip(g.people()).zip(&g.players).skip(1).map(of).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figures::FIGURES;

    /// However long it is, every minute is there and it takes little.
    #[test]
    fn a_long_match_is_known_to_the_minute() {
        let (mut c, gold) = (Chronicle::default(), Number::Gold.figure());
        for minute in 0..2000 {
            assert!(c.wants(minute));
            c.add(minute, &[(gold, vec![Some(minute / 3), None])]);
            assert!(!c.wants(minute));
        }
        let curve: Vec<_> = c.curve(1, Number::Gold).collect();
        assert_eq!(curve.len(), 2000);
        assert!((0..2000).zip(&curve).all(|(m, c)| *c == (m, m / 3)));
        assert_eq!(c.curve(2, Number::Gold).map(|p| p.1).max(), Some(0));
        assert_eq!(c.changes(2, gold), [(0, 0)]);
        assert_eq!(c.curve(3, Number::Gold).count() + c.curve(0, Number::Gold).count() + c.curve(1, Number::Land).count(), 0);
        assert!(bincode::serialize(&c).unwrap().len() < 2000);
    }

    /// Whoever loads an old save must not see a strength that jumps from nothing, and a number that a
    /// newer version counts begins when it does.
    #[test]
    fn what_an_old_save_did_not_know_begins_late() {
        let samples = (0..20).map(|m| (m, vec![[m; Number::ALL.len()]])).collect();
        let mut c = Chronicle { late: 12, later: 14, samples, ..Chronicle::default() };
        c.take_over();
        let first = |c: &Chronicle, n: Number| c.curve(1, n).next();
        assert_eq!((first(&c, Number::Land), first(&c, Number::Strength), first(&c, Number::Lost)), (Some((0, 0)), Some((12, 12)), Some((12, 12))));
        assert_eq!(first(&c, Number::Army), Some((14, 14)));
        assert!(c.samples.is_empty() && !c.wants(19) && c.wants(20));
        let bread = FIGURES.iter().find(|f| f.key == "bread").unwrap();
        c.add(20, &[(Number::Land.figure(), vec![Some(7)]), (bread, vec![Some(0)])]);
        c.add(21, &[(Number::Land.figure(), vec![Some(7)]), (bread, vec![Some(3)])]);
        assert_eq!(c.changes(1, bread), [(20, 0), (21, 3)]);
        assert_eq!(c.curve(1, Number::Land).skip(18).collect::<Vec<_>>(), [(18, 18), (19, 19), (20, 7), (21, 7)]);
    }

    #[test]
    fn an_army_is_as_strong_as_so_many_swordsmen() {
        let of = |n: u32, health, blow, strength| {
            let mut a = Army::default();
            (0..n).for_each(|_| a.add(health, blow));
            a.as_many((100, 10), strength)
        };
        assert_eq!((of(0, 100, 10, 150.0), of(7, 100, 10, 100.0)), (0, 7));
        // four times the health or four times the blow is worth two of them, both of it four
        assert_eq!((of(10, 400, 10, 100.0), of(10, 100, 40, 100.0), of(10, 400, 40, 100.0)), (20, 20, 40));
        // the strength in percent makes each blow so much harder
        assert_eq!((of(100, 100, 10, 144.0), of(100, 100, 10, 25.0)), (120, 50));
    }

    #[test]
    fn a_match_is_decided_by_who_wins_or_by_the_last_who_is_out() {
        let end = |second, player, won| End { second, player, won };
        let of = |ends: &[End]| Chronicle { ends: ends.to_vec(), ..Chronicle::default() }.decided();
        assert_eq!(of(&[]), None);
        assert_eq!(of(&[end(60, 2, false), end(600, 3, false)]), Some(600));
        assert_eq!(of(&[end(60, 2, false), end(300, 1, true), end(600, 3, false)]), Some(300));
        // (nobody wrote it down then)
        assert_eq!(of(&[end(60, 2, false), end(0, 3, false)]), None);
    }
}
