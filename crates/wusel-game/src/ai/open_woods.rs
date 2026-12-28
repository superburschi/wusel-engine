// SPDX-License-Identifier: GPL-3.0-or-later

//! Trees on trodden paths. Nobody plants on a paved path or beside one, and where many walk, the wood of a forester is
//! soon full of them: half his land and more. What players do then: they place a building there and take it away
//! again. The ground under it is bare earth at once, and trees may grow there.

use super::PlayerAi;
use super::desk::Desk;
use super::eco::{Ctrl, EcoAi, Entry};
use crate::game::{Command, Game};
use crate::grid::{Pos, Spiral};
use crate::ids::{building, good};
use crate::military::bt;
use crate::nature::Search;
use crate::world::ground;
use std::cmp::Reverse;

/// What is placed for it: the largest that fits. (It never builds one of these on its own account.)
const COVERS: [u16; 2] = [building::MARKETPLACE, bt::LOOKOUT];
/// So much path a building has to cover to be worth it (cells).
const PATH: usize = 8;
/// So many places are looked at.
const TRIES: usize = 6;

/// Seldom means once in so long.
const SELDOM: u32 = 14 * 60 * 5;
/// So long all of its foresters had a look.
const A_LOOK: u32 = 14 * 100;

impl EcoAi {
    /// The time for it, and nothing is covered yet.
    fn is_its_turn(g: &Game, player: u8) -> bool {
        let covers = |e: &crate::entity::Entity| matches!(&e.kind, crate::entity::Kind::Building(h) if h.site.is_some() && COVERS.contains(&h.btype));
        g.tick % SELDOM < A_LOOK && !g.entities.of(player).any(|e| e.alive && covers(e))
    }

    /// A building it has placed only for the ground under it.
    fn only_a_cover(&self, g: &Game, player: u8, at: Pos) -> Option<u32> {
        let id = g.world.map_obj[g.world.idx(at)];
        let e = g.entities.get(id).filter(|e| e.alive && e.owner == player && e.pos == at)?;
        let h = g.entities.building(id)?;
        let asked_for = self.entries.iter().any(|(_, x)| matches!(x, Entry::Site(s) if s.pos == at && s.btype == h.btype));
        (h.site.is_some() && COVERS.contains(&h.btype) && !asked_for).then_some(e.id)
    }

    /// The wood of the forester `c`, `reach` around `center`: paths in it become earth again when he has hardly any
    /// room left.
    pub(super) fn open_wood(&self, g: &mut Desk, player: u8, pa: &PlayerAi, c: &Ctrl, center: Pos, reach: i32) {
        let skill = pa.skill_if_sturdy(g);
        let room = skill.open_woods.max(0) as usize;
        if room == 0 || pa.plants_on_paths(g) && g.tweaks.agreed.paths_planted() > 0 {
            return;
        }
        let eco = g.entity_eco(c.id);
        let wood: Vec<Pos> = Spiral::get().up_to(reach as usize).iter().map(|s| center.offset(s.dx.into(), s.dy.into())).filter(|p| g.world.inside(*p)).collect();
        let covers: Vec<u32> = wood.iter().filter_map(|p| self.only_a_cover(g, player, *p)).collect();
        if !covers.is_empty() {
            for id in covers {
                g.ai_cmd(player, Command::Demolish { id });
            }
            return;
        }
        // (a site that is only a cover looks odd to whoever plays beside it: with enough wood nobody needs that, and
        // never at two places)
        if skill.in_need > 0 && ([good::LOG, good::BOARD].iter().any(|k| pa.census.stock(*k) >= skill.in_need) || !Self::is_its_turn(g, player)) {
            return;
        }
        let has_room = wood.iter().filter(|p| g.search_target_ok(Search::TreeSeedPos, **p, eco)).nth(room - 1).is_some();
        // (the first weapons come before it, and a barracks needs the place)
        if has_room || self.alert != 0 || Self::working(pa, bt::BARRACKS) == 0 {
            return;
        }
        for btype in COVERS {
            let Some(info) = g.building_info(g.tribe_of(player), btype) else { continue };
            let paved = |at: Pos| {
                let under = info.footprint.cells(info.hotspot).map(|(x, y)| at.offset(x, y));
                under.filter(|p| g.world.inside(*p) && g.world.ground[g.world.idx(*p)] == ground::PAVED_PATH).count()
            };
            let mut at: Vec<(usize, Pos)> = wood.iter().step_by(5).map(|p| (paved(*p), *p)).filter(|x| x.0 >= PATH).collect();
            at.sort_by_key(|x| (Reverse(x.0), x.1.y, x.1.x));
            if let Some(&(_, at)) = at.iter().take(TRIES * 4).find(|x| g.check_build(player, btype, x.1).is_some()) {
                g.ai_cmd(player, Command::Build { player, btype, at });
                return;
            }
        }
    }
}
