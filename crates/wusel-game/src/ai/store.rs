// SPDX-License-Identifier: GPL-3.0-or-later

//! A store for gold and weapons only, before the barracks and right where they are to be: what the smelters and
//! smiths make is on the spot when somebody is to become a soldier, and nobody stops because there is no more room.

use super::PlayerAi;
use super::desk::Desk;
use super::eco::{EcoAi, b};
use crate::game::{Command, Game};
use crate::grid::Pos;
use crate::ids::{building, good};

/// So many boards and stones there are before it takes some of them.
const TO_SPARE: u32 = 14;
/// So much gold or so many weapons lie about that it doesn't wait for them.
const LIES_ABOUT: u32 = 8;

impl EcoAi {
    /// Where the store is to be, if it is time for it.
    pub(super) fn next_store(&self, g: &Game, pa: &PlayerAi) -> Option<Pos> {
        let c = &pa.census;
        let there = self.count_all(pa, building::STORAGEAREA) > 0 || self.no_place.iter().any(|x| x.0 == building::STORAGEAREA);
        if there || !pa.sturdy(g) || pa.skill().store == 0 || self.alert != 0 {
            return None;
        }
        let made = c.built(b::WEAPONSMITH) > 0 || c.built(b::SMELTGOLD) > 0;
        let spare = c.stock(good::BOARD).min(c.stock(good::STONE)) >= TO_SPARE;
        let lies = c.stock(good::GOLDBAR) >= LIES_ABOUT || c.stock(good::SWORD) + c.stock(good::BOW) >= LIES_ABOUT;
        let at = || [b::BARRACKS, b::WEAPONSMITH, b::SMELTGOLD].into_iter().find_map(|t| Self::mean_pos(pa, t));
        if made && spare || lies { at() } else { None }
    }

    /// Says to a new one what it is for.
    pub(super) fn tell_the_store(&self, g: &mut Desk, player: u8, pa: &PlayerAi) {
        if !pa.sturdy(g) || pa.skill().store == 0 {
            return;
        }
        for x in pa.census.buildings.iter().filter(|x| x.built && x.btype == building::STORAGEAREA) {
            let takes = g.entities.building(x.id).map_or(u64::MAX, |h| h.accept);
            for good in [good::GOLDBAR, good::SWORD, good::BOW].into_iter().filter(|k| takes & 1 << k == 0) {
                g.ai_cmd(player, Command::SetStorageAccept { id: x.id, good, on: true });
            }
        }
    }
}
