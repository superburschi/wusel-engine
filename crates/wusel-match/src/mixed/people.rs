//! Who is where, for the small maps: each game knows only its own people.

use super::s3_ground::to_s4;
use super::Mixed;
use crate::GameId;
use wusel_game::entity::Kind;
use wusel_game::grid::Pos;
use wusel_game::guests::Eye;
use wusel_game::military::warrior_type;
use wusel_s2::data::Job;
use wusel_s2::object::Kind as Kind2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Building,
    /// War machines and ships too.
    Soldier,
    Civilian,
}

/// A building or somebody of a player of one of the games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Somebody {
    /// On the map of Settlers IV.
    pub at: Pos,
    /// Counted from 1.
    pub player: u8,
    pub what: What,
}

/// Ticks until Settlers IV is told again who sees for its guests: more often than its fog asks.
pub(super) const EYES: u32 = 20;
/// So far ships and war machines of guests see, as those of Settlers IV.
const VEHICLE_SEES: i32 = 20;

impl Mixed {
    /// On this land everybody sees by the rules of Settlers IV. It knows the land and the towers of
    /// its guests; here it learns where their soldiers, ships and lookouts are.
    pub(super) fn look_out(&mut self) {
        let (soldier, lookout) = (self.s4.guest_soldier_sees(), self.s4.numbers().lookout_sight);
        let mut eyes = Vec::new();
        if let Some(s3) = self.s3() {
            let movables = s3.movables.iter().filter(|m| m.visible && m.aboard.is_none() && !s3.is_guest(m.player));
            eyes.extend(movables.filter_map(|m| {
                let radius = if m.kind.is_ship() || m.kind.is_machine() { VEHICLE_SEES } else if m.kind.is_soldier() { soldier } else { return None };
                Some(Eye { owner: m.player + 1, at: to_s4(m.pos), radius })
            }));
            let lookouts = s3.buildings.iter().filter(|b| b.kind == wusel_s3::kinds::BuildingKind::LookoutTower && b.is_occupied() && !s3.is_guest(b.player));
            eyes.extend(lookouts.map(|b| Eye { owner: b.player + 1, at: to_s4(b.pos), radius: lookout }));
        }
        if let Some(s2) = self.s2() {
            eyes.extend(s2.objects().filter_map(|(id, o)| {
                let (player, radius) = match &o.kind {
                    // (scouts look around for their player, too)
                    Kind2::Figure(f) if (f.job.is_soldier() || f.job == Job::Scout) && s2.world.figures(o.pos).contains(&id) => (f.player, soldier),
                    Kind2::Ship(s) => (s.player, VEHICLE_SEES),
                    Kind2::Building(b) if b.typ == wusel_s2::data::BuildingType::LookoutTower && b.has_worker() => (b.node.player, lookout),
                    _ => return None,
                };
                (!s2.is_guest(player)).then(|| Eye { owner: player + 1, at: self.grid().cell(o.pos), radius })
            }));
        }
        self.s4.guest_eyes = eyes;
    }

    /// Where the finished military buildings of the guests stand, with the player.
    pub fn towers(&self) -> Vec<(Pos, u8)> {
        let mut all = Vec::new();
        if let Some(s3) = self.s3() {
            let own = s3.buildings.iter().filter(|b| b.kind.is_military() && !s3.is_guest(b.player));
            all.extend(own.map(|b| (to_s4(b.pos), b.player + 1)));
        }
        if let Some(s2) = self.s2() {
            all.extend(s2.objects().filter_map(|(_, o)| {
                let Kind2::Building(b) = &o.kind else { return None };
                let holds = matches!(b.what, wusel_s2::buildings::What::Military(_)) || b.typ == wusel_s2::data::BuildingType::Headquarters;
                (holds && !s2.is_guest(b.node.player)).then(|| (self.grid().cell(o.pos), b.node.player + 1))
            }));
        }
        all
    }

    /// Everybody who can be seen outside, and all buildings, but not of the game `but`.
    pub fn people(&self, but: GameId) -> Vec<Somebody> {
        let mut all = Vec::new();
        if but != GameId::S4 {
            let own = self.s4.entities.iter().filter(|e| e.alive && e.owner != 0 && !self.s4.is_guest(e.owner));
            all.extend(own.filter_map(|e| {
                let what = match &e.kind {
                    Kind::Building(_) => What::Building,
                    Kind::Settler(s) if !s.visible => return None,
                    Kind::Settler(s) if warrior_type(s.stype) == 0 => What::Civilian,
                    Kind::Settler(_) | Kind::Vehicle(_) => What::Soldier,
                    _ => return None,
                };
                Some(Somebody { at: e.pos, player: e.owner, what })
            }));
        }
        if let Some(s3) = self.s3().filter(|_| but != GameId::S3) {
            let own = s3.buildings.iter().filter(|b| !s3.is_guest(b.player));
            all.extend(own.map(|b| Somebody { at: to_s4(b.pos), player: b.player + 1, what: What::Building }));
            let own = s3.movables.iter().filter(|m| m.visible && m.aboard.is_none() && !s3.is_guest(m.player));
            all.extend(own.map(|m| {
                let what = if m.kind.is_soldier() { What::Soldier } else { What::Civilian };
                Somebody { at: to_s4(m.pos), player: m.player + 1, what }
            }));
        }
        if let Some(s2) = self.s2().filter(|_| but != GameId::S2) {
            all.extend(s2.objects().filter_map(|(id, o)| {
                let (player, what) = match &o.kind {
                    Kind2::Building(b) => (b.node.player, What::Building),
                    Kind2::Site(s) => (s.node.player, What::Building),
                    Kind2::Figure(f) if s2.world.figures(o.pos).contains(&id) => (f.player, if f.job.is_soldier() { What::Soldier } else { What::Civilian }),
                    Kind2::Ship(s) => (s.player, What::Soldier),
                    _ => return None,
                };
                (!s2.is_guest(player)).then(|| Somebody { at: self.grid().cell(o.pos), player: player + 1, what })
            }));
        }
        all
    }
}
