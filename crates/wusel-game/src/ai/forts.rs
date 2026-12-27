// SPDX-License-Identifier: GPL-3.0-or-later

//! What the three levels of a free match do for their defence once they have an army: a castle and large
//! towers beside the barracks, and in the towers near somebody else's land there stand the strongest of
//! those around.
//! The original's build small towers only, with one soldier in each.

use super::PlayerAi;
use super::desk::Desk;
use super::eco::{EcoAi, b};
use super::mil::MilAi;
use super::steer::is_scarce;
use crate::entity::Id;
use crate::game::{Command, Game};
use crate::grid::Pos;
use crate::military::{TowerOp, bt, warrior_type, wt};

/// Soldiers it has before the first castle, and more for each one after that and for each large tower.
const ARMY: i32 = 40;
const ARMY_EACH: i32 = 25;
/// It mans its towers well with so many times as many soldiers as they hold.
const TO_SPARE: usize = 3;

impl EcoAi {
    /// The next castle or, once there are enough of them, the next large tower, and where it belongs:
    /// beside the barracks, one at a time.
    pub(super) fn next_fort(&self, g: &Game, player: u8, pa: &PlayerAi) -> Option<(u16, Pos)> {
        if !pa.has_ways_of_its_own(g) || self.alert != 0 {
            return None;
        }
        let there = [bt::CASTLE, bt::BIG_TOWER].map(|t| self.count_all(pa, t));
        let stand = [bt::CASTLE, bt::BIG_TOWER].map(|t| pa.census.built(t));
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
    /// beside them; in the others one is enough.
    pub(super) fn man_well(&self, g: &mut Desk, player: u8, pa: &PlayerAi, tower: Id, (exposed, attacked): (bool, bool)) {
        if !pa.has_ways_of_its_own(g) || pa.skill().manned == 0 || attacked {
            return;
        }
        let Some(t) = g.mil.towers.get(&tower).filter(|t| t.occupied) else { return };
        let holds = [false, true].map(|top| t.top.iter().filter(|x| **x == top).count() as u8);
        let wish = t.wish;
        let op = if !exposed {
            (wish[0] + wish[1] > 1).then_some(TowerOp::ReleaseAllButOne)
        } else {
            let free = self.pool(g, player, pa);
            let soldiers = free.iter().filter(|u| matches!(warrior_type(u.1), wt::SWORD | wt::BOW)).count();
            if wish != holds {
                (soldiers >= TO_SPARE * usize::from(holds[0] + holds[1])).then_some(TowerOp::Fill)
            } else {
                // (nobody who is on his way to an enemy)
                let next = g.stronger_beside(tower).filter(|x| free.iter().any(|u| u.0 == x.1));
                next.map(|x| TowerOp::Less { kind: x.0 as u8 })
            }
        };
        if let Some(op) = op {
            g.ai_cmd(player, Command::TowerCommand { id: tower, op });
        }
    }
}
