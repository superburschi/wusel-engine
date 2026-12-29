//! Priests: whom they go with, and which spell they cast where.

use super::desk::Desk;
use super::mil::{MilAi, Priest, is_fighter, sk};
use super::{PlayerAi, pct, var};
use crate::entity::Id;
use crate::folk::Effect;
use crate::game::{Command, Game};
use crate::grid::Pos;
use crate::magic::spell;
use crate::military::{warrior_type, wt};
use std::cmp::Reverse;

/// How far a priest looks for somebody a spell is good for.
const SEES: i32 = 20;
/// One of the three spells for the fight, or none, is as likely as the others.
const LIKELY: i64 = 5;

/// Who stands around a priest.
struct Around {
    at: Pos,
    player: u8,
    /// Fighters: who, where, whose, and what kind of settler.
    units: Vec<(Id, Pos, u8, u16)>,
    foes: Vec<bool>,
}

type Unit = (Id, Pos, u8, u16);

impl Around {
    fn new(g: &Game, player: u8, at: Pos) -> Self {
        let fighter = |(&id, u): (&Id, &crate::military::Unit)| {
            let e = g.entities.get(id).filter(|e| !u.inside && u.recruit.is_none() && e.alive && e.uid == u.uid)?;
            let s = g.entities.settler(id)?;
            (is_fighter(s.stype) && e.pos.dist(at) <= SEES).then_some((id, e.pos, e.owner, s.stype))
        };
        let units = g.mil.units.iter().filter_map(fighter).collect();
        Self { at, player, units, foes: (0..=g.players.len() as u8).map(|o| g.enemies(player, o)).collect() }
    }

    fn is_foe(&self, owner: u8) -> bool {
        self.foes.get(usize::from(owner)).copied().unwrap_or(false)
    }

    fn foe(&self, u: &Unit) -> bool {
        self.is_foe(u.2)
    }

    fn own(&self, u: &Unit) -> bool {
        u.2 == self.player
    }

    fn count(&self, is: impl Fn(&Unit) -> bool) -> i64 {
        self.units.iter().filter(|u| is(u)).count() as i64
    }

    fn nearest(&self, is: impl Fn(&Unit) -> bool, within: i32) -> Option<Pos> {
        let near = self.units.iter().filter(|u| is(u) && u.1.dist(self.at) <= within);
        near.min_by_key(|u| (u.1.dist(self.at), u.0)).map(|u| u.1)
    }

    fn nearest_tower(&self, g: &Game, whose: impl Fn(u8) -> bool) -> Option<Pos> {
        let towers = g.mil.towers.keys().filter_map(|&id| g.entities.get(id));
        let near = towers.filter(|e| e.alive && whose(e.owner) && e.pos.dist(self.at) <= SEES);
        near.min_by_key(|e| (e.pos.dist(self.at), e.id)).map(|e| e.pos)
    }
}

/// Somewhere on the map, for those who are sent far away.
fn far_away(g: &mut Desk) -> Option<Pos> {
    let (w, h) = (g.world.w.max(33) as u32, g.world.h.max(33) as u32);
    (0..5).find_map(|_| {
        let c = Pos::new((g.rng.next() % (w - 32) + 16) as i32, (g.rng.next() % (h - 32) + 16) as i32);
        (g.world.inside(c) && !g.world.blocked(c)).then_some(c)
    })
}

/// Where at least six own soldiers stand idle, too far from `at` to come in time: most of them.
fn help_from(g: &Game, player: u8, at: Pos) -> Option<Pos> {
    let idle = g.units_of(player).filter(|(_, u, _)| !u.inside && u.recruit.is_none() && u.target == 0);
    let far: Vec<Pos> = idle.filter(|(e, _, s)| is_fighter(s.stype) && e.pos.dist(at) > 30).map(|(e, ..)| e.pos).collect();
    let around = |c: Pos| far.iter().filter(|p| p.dist(c) <= 8).count();
    let best = far.iter().map(|&c| (around(c), Reverse((c.x, c.y)), c)).max_by_key(|b| (b.0, b.1))?;
    (best.0 >= 6).then_some(best.2)
}

impl MilAi {
    pub(super) fn assign_priests(&mut self, g: &Game, pool: &[(Id, u16, Pos)]) {
        self.priests.retain(|p| g.entities.get(p.id).is_some_and(|e| e.alive && e.uid == p.uid) && g.unit(p.id).is_some());
        for u in pool.iter().filter(|u| warrior_type(u.1) == wt::PRIEST) {
            if !self.priests.iter().any(|p| p.id == u.0) {
                let uid = g.entities.get(u.0).map_or(0, |e| e.uid);
                self.priests.push(Priest { id: u.0, uid, next: g.tick });
            }
        }
    }

    /// Priests escort the biggest squad and cast spells.
    pub(super) fn priests_tick(&mut self, g: &mut Desk, player: u8, pa: &PlayerAi) {
        if self.priests.is_empty() {
            return;
        }
        let now = g.tick;
        let squads = self.squads.iter().filter(|s| s.kind == sk::DEFENCE || s.kind == sk::ATTACK);
        let escort = squads.max_by_key(|s| (s.members.len(), Reverse(s.id))).and_then(|s| Self::squad_center(g, s));
        for k in 0..self.priests.len() {
            let Priest { id, uid, next } = self.priests[k];
            if next > now {
                continue;
            }
            let Some(at) = g.entities.get(id).filter(|e| e.alive && e.uid == uid).map(|e| e.pos) else { continue };
            self.priests[k].next = now + self.priest(g, player, pa, (id, at), escort);
        }
    }

    /// What one of them does now, and when he thinks again.
    fn priest(&self, g: &mut Desk, player: u8, pa: &PlayerAi, (id, at): (Id, Pos), escort: Option<Pos>) -> u32 {
        const THINKS: u32 = 30;
        if g.unit(id).is_some_and(|u| u.spell.is_some() || u.inside) {
            return THINKS;
        }
        if let Some((spell, at)) = self.choose_spell(g, player, pa, at) {
            g.ai_cmd(player, Command::CastSpell { priest: id, spell, at });
            return 45 + (g.rng.next() & 31);
        }
        if let Some(to) = escort.filter(|c| c.dist(at) > 10 && g.unit(id).is_some_and(|u| u.dest.is_none())) {
            g.ai_cmd(player, Command::MoveUnits { player, ids: vec![id], to, flags: 0 });
        }
        THINKS
    }

    /// Spell decision of one priest.
    fn choose_spell(&self, g: &mut Desk, player: u8, pa: &PlayerAi, at: Pos) -> Option<(u8, Pos)> {
        if pa.var(var::MAGIC_MODE) != 0 || g.peace() {
            return None;
        }
        let mask = pa.var(var::SPELL_MASK) as u32;
        let mana = g.players[player as usize - 1].mana as i32;
        let allowed = [4, 5, 6, 7].map(|k: u8| mask & (1 << k) != 0 && g.spell_cost(player, k) <= mana);
        if !allowed.contains(&true) {
            return None;
        }
        let around = Around::new(g, player, at);
        let tribe = g.tribe_of(player);
        // Viking: Thor's hammer first
        if tribe == 1 && allowed[3] && g.rng.next() < pct(15) {
            if let Some(t) = around.nearest_tower(g, |o| around.is_foe(o)) {
                return Some((spell::SPECIAL, t));
            }
        }
        let enemies = around.count(|u| around.foe(u));
        if enemies == 0 || enemies < 5 && (g.rng.next() as i64) >= enemies * pct(20) as i64 {
            return None;
        }
        let for_the_fight = [allowed[0], allowed[1], allowed[2]];
        if crate::folk::get(tribe).is_some() {
            return folk_spell(g, tribe, &around, for_the_fight);
        }
        let mut weights = weights(g, tribe, &around);
        for (w, allowed) in weights.iter_mut().zip(for_the_fight) {
            *w *= i64::from(allowed);
        }
        // (or none of them)
        let mut r = (g.rng.next() as i64) % (weights.iter().sum::<i64>() + LIKELY);
        let pick = weights.iter().position(|w| {
            r -= w;
            r < 0
        })?;
        Some((spell::DEFENCE + pick as u8, target(g, (tribe, pick), &around)?))
    }
}

/// How likely each of the three spells for the fight is for one of the original's tribes: none that has too few
/// around it that it is good for.
fn weights(g: &mut Desk, tribe: u8, around: &Around) -> [i64; 3] {
    let mut too_few = |n: i64, percent: u32| (g.rng.next() as i64) >= n * pct(percent) as i64;
    let allies = around.units.len() as i64 - around.count(|u| around.foe(u));
    let mut w = [LIKELY; 3];
    match tribe {
        0 | 1 => {
            if allies < 10 && too_few(allies, 10) {
                w[usize::from(tribe)] = 0;
            }
        }
        2 => {
            let bowmen = around.count(|u| around.foe(u) && warrior_type(u.3) == wt::BOW);
            if bowmen < 10 && too_few(bowmen, 10) {
                w[1] = 0;
            }
            if allies < 5 || allies < 10 && too_few(allies - 5, 20) {
                w[2] = 0;
            }
        }
        _ => {
            w[1] = 0;
            if around.count(|u| around.foe(u) && warrior_type(u.3) != wt::BOW) == 0 {
                w[0] = 0;
            }
            let enemies = around.count(|u| around.foe(u));
            if enemies < 10 && too_few(enemies - 5, 20) {
                w[2] = 0;
            }
        }
    }
    w
}

/// Where one of the original's tribes casts that spell.
fn target(g: &mut Desk, spell: (u8, usize), around: &Around) -> Option<Pos> {
    let own = |u: &Unit| around.own(u);
    let foe = |u: &Unit| around.foe(u);
    match spell {
        (0, 0) => around.nearest(|u| own(u) && matches!(warrior_type(u.3), wt::SWORD | wt::LEADER), 15).or_else(|| around.nearest(own, SEES)),
        (1, 1) => around.nearest(own, SEES),
        (2, 0) => far_away(g),
        (2, 1) => around.nearest(|u| foe(u) && warrior_type(u.3) == wt::BOW, SEES),
        (2, _) => around.nearest(own, SEES),
        (0 | 1, _) => around.nearest(foe, SEES),
        (_, 0) => around.nearest_tower(g, |o| o == around.player),
        _ => around.nearest(foe, SEES),
    }
}

/// The spell of a priest whose tribe has a table: each of the three for the fight that the mana is there for is as
/// likely as the others and as none, if there is somebody it is good for.
fn folk_spell(g: &mut Desk, tribe: u8, around: &Around, allowed: [bool; 3]) -> Option<(u8, Pos)> {
    // who a spell is good for, and how many of them make it worth its price
    let mut choices: Vec<(u8, Pos)> = Vec::new();
    for (k, _) in (spell::DEFENCE..).zip(allowed).filter(|x| x.1) {
        let what = crate::folk::effect(tribe, k);
        let suits = |u: &Unit| match what {
            Effect::Pioneers | Effect::NoArrows | Effect::Of(2, spell::ATTACK) => around.foe(u) && warrior_type(u.3) == wt::BOW,
            Effect::Of(1, spell::ATTACK) => around.own(u) && warrior_type(u.3) != wt::BOW,
            Effect::Of(0, spell::DEFENCE) | Effect::Of(2, spell::SOLDIERS) | Effect::Of(4, spell::ATTACK) => around.own(u),
            _ => around.foe(u),
        };
        let enough = if matches!(what, Effect::Pioneers | Effect::NoArrows) { 4 } else { 6 };
        let place = match what {
            // where most of the others stand together
            Effect::CallHelp => help_from(g, around.player, around.at),
            _ if around.count(suits) < enough => None,
            // the enemies around the priest go far away
            Effect::Of(2, spell::DEFENCE) => far_away(g),
            _ => around.nearest(suits, SEES),
        };
        choices.extend(place.map(|p| (k, p)));
    }
    if choices.is_empty() {
        return None;
    }
    let pick = g.rng.next() as usize % (choices.len() + 1);
    choices.get(pick).copied()
}
