// SPDX-License-Identifier: GPL-3.0-or-later

//! No house where its people have nothing to do: a waterworks without a river, a fisher without
//! fish, a stonecutter without rocks, a hunter without animals. Such a place is not chosen, and a
//! house that has nothing around it any more looks for it farther away or is given up. And
//! stones: stonecutters at the rocks come first, and mines for what they do not bring.
//!
//! (Measured with a plan, 16 towns on four maps, an hour and a half: when a stonecutter's successor is begun before its
//! rocks are gone, 569 stones are cut instead of 533, and there are as many soldiers. New ones that keep away from rocks
//! others work at: 552 stones, and a tenth fewer soldiers; why was not looked into.)

use std::collections::BTreeMap;

use super::PlayerAi;
use super::eco::{Ctrl, EcoAi, Search as Places, b};
use super::desk::Desk;
use super::needs::ROCKS;
use crate::game::{Command, Game};
use crate::grid::{Pos, Spiral};
use crate::ids::good;
use crate::nature::Search;

/// So far away from the house the working area goes, at most.
const FARTHEST: i32 = 40;
/// A stonecutter for so many stones in the rocks, and so many of them at most.
const ROCKS_EACH: u32 = 40;
const MOST_CUTTERS: usize = 6;
/// With a plan: stones in the rocks on its own land for each stonecutter. With fewer it looks for new land first.
const FOR_ONE_MORE: u32 = 20;
/// Less coal or ore than this in all its stores and houses: somebody waits for it.
const HARDLY_ANY: u32 = 8;

/// So many animals have to be about for a hunter: fewer are shot before his hut has paid.
const HERD: usize = 5;

/// Houses whose people fetch something out of a working area in which it may be missing.
pub(super) fn fetches(btype: u16) -> bool {
    matches!(btype, b::WATERWORKS | b::FISHER | b::STONECUTTER | b::HUNTER)
}

/// Where the nearest thing is that somebody from a house of this kind can fetch, at most `reach`
/// away from `at`.
fn nearest(g: &Game, btype: u16, at: Pos, reach: i32, eco: u32) -> Option<Pos> {
    let what = match btype {
        b::WATERWORKS => Search::Water,
        b::FISHER => Search::Fish,
        b::STONECUTTER => Search::Stone,
        _ => return g.huntable(eco).filter(|p| p.dist(at) <= reach).min_by_key(|p| (p.dist(at), p.y, p.x)),
    };
    let around = Spiral::get().up_to(reach.max(1) as usize).iter().map(|e| at.offset(e.dx.into(), e.dy.into()));
    around.into_iter().find(|&p| g.search_target_ok(what, p, eco))
}

fn reach(g: &Game, player: u8, btype: u16) -> i32 {
    super::info(g, g.tribe_of(player), btype).map_or(10, |i| i.working_area_radius.clamp(1, FARTHEST))
}

impl EcoAi {
    /// How far a house of this kind at `pos` would have to go for the first thing it fetches;
    /// `None` if there is nothing in the working area it begins with.
    pub(super) fn first_way(&self, g: &Game, player: u8, s: &Places, pos: Pos) -> Option<i32> {
        let (x, y) = g.first_work_center(player, s.btype).unwrap_or_default();
        let center = pos.offset(x, y);
        if s.btype == b::HUNTER && g.huntable(self.eco).filter(|p| p.dist(center) <= FARTHEST).nth(HERD - 1).is_none() {
            return None;
        }
        nearest(g, s.btype, center, reach(g, player, s.btype), self.eco).map(|p| p.dist(center))
    }

    /// The working area goes to the nearest thing to fetch when nothing is left in it. True if there
    /// is nothing far and wide: the house is given up.
    pub(super) fn has_nothing_to_do(&self, g: &mut Desk, player: u8, c: &Ctrl, area: Pos) -> bool {
        let eco = g.entity_eco(c.id);
        if nearest(g, c.btype, area, reach(g, player, c.btype), eco).is_some() {
            return false;
        }
        let order = match nearest(g, c.btype, c.pos, FARTHEST, eco) {
            Some(at) => Command::SetWorkArea { id: c.id, at },
            None => Command::Demolish { id: c.id },
        };
        let given_up = matches!(order, Command::Demolish { .. });
        g.ai_cmd(player, order);
        given_up
    }

    /// The mine its smelters and smiths wait for, those being built as well, one at a time and no more than
    /// there are of them, if its people would find something to eat. (What its mines should bring by the numbers says little:
    /// they find something in one dig of two, and the coal for the gold is in no such sum.)
    pub(super) fn next_mine(&self, g: &Game, pa: &PlayerAi) -> Option<u16> {
        let early = match pa.skill_if_sturdy(g).mines {
            0 => return None,
            n => n > 1,
        };
        let c = &pa.census;
        let users: [(u16, u8, &[u16]); 3] = [
            (b::COALMINE, good::COAL, &[b::SMELTIRON, b::SMELTGOLD, b::WEAPONSMITH]),
            (b::IRONMINE, good::IRONORE, &[b::SMELTIRON]),
            (b::GOLDMINE, good::GOLDORE, &[b::SMELTGOLD]),
        ];
        let waits = |&(mine, good_, by): &(u16, u8, &[u16])| {
            let begun = self.planned(mine) > 0 || c.buildings.iter().any(|x| !x.built && x.btype == mine);
            c.stock(good_) < HARDLY_ANY && !begun && c.built(mine) < by.iter().map(|t| if early { c.count(*t) } else { c.built(*t) }).sum()
        };
        let there = |mine: u16| !Self::lacks_food(pa, mine) && !self.no_place.iter().any(|x| x.0 == mine);
        users.iter().filter(|u| waits(u)).map(|u| u.0).find(|m| there(*m))
    }

    /// With a plan: there are rocks for one stonecutter more.
    pub(super) fn has_rocks_for_more(&self, g: &Game, player: u8, pa: &PlayerAi) -> bool {
        let at_work = self.count_all(pa, b::STONECUTTER).saturating_sub(self.spent(g, player, pa));
        self.in_ground(g, player, ROCKS) / FOR_ONE_MORE > at_work as u32
    }

    /// With a plan: stonecutters that have hardly any stones left within reach, those that share a rock one after the
    /// other. Until their successors stand they go on.
    pub(super) fn spent(&self, g: &Game, player: u8, pa: &PlayerAi) -> usize {
        let least = pa.skill().spent;
        if least == 0 || !pa.follows_a_plan() {
            return 0;
        }
        let far = reach(g, player, b::STONECUTTER);
        let mut taken: BTreeMap<usize, u32> = BTreeMap::new();
        let mut finds_enough = |id, at: Pos| {
            let Some((x, y)) = g.entities.building(id).map(|b| b.work_center) else { return true };
            let area = at.offset(x, y);
            let mut need = least;
            for p in Spiral::get().up_to(far as usize).iter().map(|e| area.offset(e.dx.into(), e.dy.into())) {
                if need == 0 {
                    break;
                }
                if !g.search_target_ok(Search::Stone, p, self.eco) {
                    continue;
                }
                let i = g.world.idx(p);
                let used = taken.entry(i).or_default();
                let left = u32::from(g.stands_at(i) & 15).saturating_sub(*used).min(need);
                *used += left;
                need -= left;
            }
            need == 0
        };
        pa.census.buildings.iter().filter(|x| x.built && x.btype == b::STONECUTTER).filter(|x| !finds_enough(x.id, x.pos)).count()
    }

    /// Stones are short, and there are rocks for one stonecutter more.
    pub(super) fn wants_stonecutter(&self, g: &Game, player: u8, pa: &PlayerAi) -> bool {
        let (short, has) = (pa.census.stock(good::STONE) < pa.skill().enough, self.count_all(pa, b::STONECUTTER));
        short && has < MOST_CUTTERS && !self.no_place.iter().any(|x| x.0 == b::STONECUTTER) && self.in_ground(g, player, ROCKS) / ROCKS_EACH > has as u32
    }
}
