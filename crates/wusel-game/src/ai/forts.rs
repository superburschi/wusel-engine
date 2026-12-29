// SPDX-License-Identifier: GPL-3.0-or-later

//! What the three levels of a free match do for their defence once they have an army: more barracks for a
//! bigger town, a castle and large towers beside them with some of those who wait at home in them, and in
//! the towers near somebody else's land there stand the strongest of those around.
//! The original's build small towers only, with one soldier in each.

use super::PlayerAi;
use super::desk::Desk;
use super::eco::{EcoAi, b};
use super::mil::{MilAi, sk};
use super::steer::is_scarce;
use crate::entity::Id;
use crate::game::{Command, Game};
use crate::grid::Pos;
use crate::ids::good;
use crate::military::{TowerOp, bt, warrior_type, wt};

/// Soldiers it has before the first castle, and more for each one after that and for each large tower.
const ARMY: i32 = 40;
const ARMY_EACH: i32 = 25;
/// It mans its towers well with so many times as many soldiers as they hold.
const TO_SPARE: usize = 3;
/// One barracks is enough for so many weaponsmiths.
const SMITHS_EACH: usize = 4;
/// Weapons of a kind that lie about because the barracks have no room for them.
const LEFT_OUTSIDE: u32 = 4;
/// So far around a castle those stand who may go into it.
const AROUND: [i32; 2] = [20, 40];

/// Whether so many barracks are too few for its weaponsmiths. `full`: they have no room for the weapons
/// that lie about.
fn too_few_barracks(there: usize, most: usize, smiths: usize, full: bool) -> bool {
    there > 0 && there < most && (full || smiths >= SMITHS_EACH * there)
}

impl EcoAi {
    /// One barracks more, when those it has all stand (the first one belongs to the usual order of things).
    pub(super) fn wants_barracks(&self, g: &Game, pa: &PlayerAi) -> bool {
        let built = pa.census.built(b::BARRACKS);
        pa.has_ways_of_its_own(g)
            && self.count_all(pa, b::BARRACKS) == built
            && too_few_barracks(built, pa.skill().barracks, pa.census.built(b::WEAPONSMITH), Self::barracks_are_full(g, pa))
            && !self.no_place.iter().any(|x| x.0 == b::BARRACKS)
    }

    /// More weapons lie about than its barracks have room for, although there is gold for them.
    fn barracks_are_full(g: &Game, pa: &PlayerAi) -> bool {
        let barracks = || pa.census.buildings.iter().filter(|x| x.btype == b::BARRACKS).filter_map(|x| g.entities.building(x.id));
        let piles = |good: u8| barracks().filter_map(move |x| x.piles.iter().filter_map(|p| g.entities.pile(*p)).find(|p| p.good == good));
        let most = g.numbers().pile as u8;
        let full = |good: u8| pa.census.stock(good) >= LEFT_OUTSIDE && piles(good).all(|p| !p.has_space(most));
        // (somebody of the third level takes two bars)
        piles(good::GOLDBAR).all(|p| p.available() >= 2) && [good::SWORD, good::BOW].into_iter().any(full)
    }

    /// Its castles and large towers, those being built, too; the large tower it begins with is none of them.
    pub(super) fn forts(&self, pa: &PlayerAi) -> [usize; 2] {
        [self.count_all(pa, bt::CASTLE), self.count_all(pa, bt::BIG_TOWER).saturating_sub(pa.skill().begins_large)]
    }

    /// The next castle or, once there are enough of them, the next large tower, and where it belongs:
    /// beside the barracks, one at a time.
    pub(super) fn next_fort(&self, g: &Game, player: u8, pa: &PlayerAi) -> Option<(u16, Pos)> {
        if !pa.has_ways_of_its_own(g) || self.alert != 0 {
            return None;
        }
        let there = self.forts(pa);
        let stand = [pa.census.built(bt::CASTLE), pa.census.built(bt::BIG_TOWER).saturating_sub(pa.skill().begins_large)];
        let forts = there[0] + there[1];
        let army = g.ai.eval.get(usize::from(player) - 1).map_or(0, |e| e.swordsmen + e.bowmen);
        if there != stand || army < ARMY + ARMY_EACH * forts as i32 {
            return None;
        }
        // (never more castles than barracks)
        let castles = pa.census.built(b::BARRACKS).min(pa.skill().castles.max(0) as usize);
        let btype = match () {
            _ if there[0] < castles => bt::CASTLE,
            _ if there[1] < pa.skill().large.max(0) as usize => bt::BIG_TOWER,
            _ => return None,
        };
        // (boards and stones are hardly ever left over: the first castle does not wait for that)
        let affords = forts == 0 || !is_scarce(pa) && self.enough_for(g, player, pa, btype) > 0;
        let may = affords && !self.no_place.iter().any(|x| x.0 == btype);
        if may { Self::mean_pos(pa, b::BARRACKS).map(|at| (btype, at)) } else { None }
    }
}

impl Game {
    /// Whoever leaves a tower of this player is the weakest in it, and the strongest around take his place.
    pub(crate) fn mans_towers_well(&self, player: u8) -> bool {
        self.ai_level(player) > 0 && self.ai.players.get(usize::from(player).wrapping_sub(1)).is_some_and(|p| p.has_ways_of_its_own(self) && p.skill().manned > 0)
    }
}

impl MilAi {
    /// Towers near somebody else's land are full, and nobody in them is weaker than those who stand
    /// beside them. In castles and large towers there are some of those who wait at home, the strongest,
    /// too; in the others one is enough.
    pub(super) fn man_well(&self, g: &mut Desk, player: u8, pa: &PlayerAi, tower: Id, (exposed, attacked): (bool, bool)) {
        if !pa.has_ways_of_its_own(g) || pa.skill().manned == 0 || attacked {
            return;
        }
        let Some(t) = g.mil.towers.get(&tower).filter(|t| t.occupied) else { return };
        let holds = [false, true].map(|top| t.top.iter().filter(|x| **x == top).count() as u8);
        let wish = t.wish;
        let garrison = match g.entities.building(tower).map(|x| x.btype) {
            // (before there is a barracks the next towers need everybody)
            Some(bt::CASTLE | bt::BIG_TOWER) if pa.census.built(b::BARRACKS) > 0 => pa.skill().garrison,
            _ => 0,
        };
        // (nobody who is on his way to an enemy)
        let mut free: Vec<(Id, u16)> = self.pool(g, player, pa).iter().map(|u| (u.0, u.1)).collect();
        // (somebody goes out again when a new tower has nobody else)
        let sent_for = |id: Id| self.occupation.iter().any(|o| o.0 == id);
        let empty = |x: &&super::Bld| x.built && bt::is_tower(x.btype) && g.mil.towers.get(&x.id).is_none_or(|t| !t.occupied) && !sent_for(x.id);
        let called = garrison > 0 && !exposed && free.is_empty() && wish[0] + wish[1] > 1 && pa.census.buildings.iter().any(|x| empty(&x));
        if garrison > 0 {
            let at_home = self.squads.iter().filter(|s| s.kind != sk::ATTACK).flat_map(|s| &s.members);
            free.extend(at_home.filter_map(|m| Some((m.0, g.entities.settler(m.0)?.stype))));
        }
        free.retain(|u| matches!(warrior_type(u.1), wt::SWORD | wt::BOW));
        let better = || g.stronger_beside(tower).filter(|x| free.iter().any(|u| u.0 == x.1)).map(|x| TowerOp::Less { kind: x.0 as u8 });
        let op = if exposed && free.len() >= TO_SPARE * usize::from(holds[0] + holds[1]) {
            if wish != holds { Some(TowerOp::Fill) } else { better() }
        } else if called {
            Some(TowerOp::ReleaseAllButOne)
        } else if garrison > 0 {
            // (one after the other: first of the kind of which more are missing)
            let goes = |k: &usize| wish[*k] < holds[*k] && g.strongest_near(tower, *k, &AROUND).is_some_and(|id| free.iter().any(|u| u.0 == id));
            let kinds = if holds[1] - wish[1].min(holds[1]) > holds[0] - wish[0].min(holds[0]) { [1, 0] } else { [0, 1] };
            let enough = free.len() >= garrison as usize * usize::from(wish[0] + wish[1] + 1);
            let next = kinds.into_iter().find(|k| enough && goes(k));
            next.map(|k| TowerOp::More { kind: k as u8 }).or_else(better)
        } else if !exposed {
            (wish[0] + wish[1] > 1).then_some(TowerOp::ReleaseAllButOne)
        } else if wish == holds {
            better()
        } else {
            None
        };
        if let Some(op) = op {
            g.ai_cmd(player, Command::TowerCommand { id: tower, op });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::too_few_barracks;

    #[test]
    fn more_barracks_for_more_smiths() {
        let after = |smiths: usize, most: usize| (1..).find(|n| !too_few_barracks(*n, most, smiths, false)).unwrap();
        assert_eq!([0, 3, 4, 7, 8, 20].map(|smiths| after(smiths, 3)), [1, 1, 2, 2, 3, 3]);
        assert_eq!(after(20, 2), 2);
        assert!(too_few_barracks(1, 2, 1, true), "weapons wait outside");
        assert!(!too_few_barracks(0, 3, 9, true), "the first one has its own time");
    }
}
