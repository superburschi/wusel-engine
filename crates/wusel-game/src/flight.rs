//! Civilians on land that is not their player's: nobody's, an ally's or an enemy's.
//!
//! Whoever is set free there, or whose land is taken under his feet, walks home: to the first cell
//! of his own land around him. Without one near enough he wanders about; after four walks he is
//! gone. Only who was put down there by a map or its script, and is no carrier, stays where he is
//! until the land changes its owner. Crossing foreign land on a job does nothing.

use crate::entity::{Activity, Id, Kind};
use crate::game::Game;
use crate::grid::{Pos, Spiral};
use crate::ids::settler;
use crate::military::warrior_type;
use crate::walk::wflag;

/// In `Military::fleeing`: no count of walks, but whose land it is that he was put down on.
const STAYS: u8 = 0x80;
/// So many walks, home or anywhere.
const WALKS: u8 = 4;
/// So far around him he finds his own land.
const HOME: usize = 50;
/// Out of the cells next to him he wanders to one of so many.
const ANYWHERE: u32 = 256;
/// How often he looks for a cell to wander to.
const LOOKS: usize = 64;

impl Game {
    /// Somebody free who belongs to the economy.
    fn is_civilian(&self, id: Id) -> Option<(u32, Pos, u8)> {
        let e = self.entities.get(id).filter(|e| e.alive && e.owner != 0)?;
        let Kind::Settler(s) = &e.kind else { return None };
        let own = warrior_type(s.stype) == 0 && !crate::dark::walks_freely(s.stype);
        // (whoever has given up for good has no land, and his people stand still)
        let own = own && !self.stands(e.owner);
        (own && s.home == 0 && s.visible && matches!(s.activity, Activity::Idle)).then_some((e.uid, e.pos, e.owner))
    }

    /// Is he on his way off foreign land?
    pub(crate) fn flees(&self, id: Id) -> bool {
        let known = self.mil.fleeing.get(&id);
        known.is_some_and(|f| f.1 & STAYS == 0 && self.entities.get(id).is_some_and(|e| e.uid == f.0))
    }

    /// Nobody noted who had been put down on foreign land (saves up to version 0.5.4945).
    pub(crate) fn all_put_down(&mut self) {
        let all: Vec<Id> = self.entities.iter().filter(|e| matches!(e.kind, Kind::Settler(_))).map(|e| e.id).collect();
        for id in all {
            self.put_down(id);
        }
    }

    /// He was put down here by a map or a script, not set free: on foreign land he stays, unless he
    /// is a carrier.
    pub(crate) fn put_down(&mut self, id: Id) {
        let Some((uid, pos, owner)) = self.is_civilian(id) else { return };
        let land = self.world.owner_at(pos);
        if land != owner {
            let carrier = self.entities.settler(id).is_some_and(|s| s.stype == settler::CARRIER);
            self.mil.fleeing.insert(id, (uid, if carrier { 0 } else { STAYS | land }));
        }
    }

    /// He has nothing to do any more: on foreign land he has to go.
    pub(crate) fn set_free(&mut self, id: Id) {
        let Some((uid, pos, owner)) = self.is_civilian(id) else { return };
        let land = self.world.owner_at(pos);
        if land == owner || self.mil.fleeing.get(&id).is_some_and(|f| f.0 == uid) || self.dark_catch(id, land, owner) {
            return;
        }
        self.mil.fleeing.insert(id, (uid, 0));
    }

    /// Once per tick: who is on his way home, and now and then who has to go.
    pub(crate) fn civilians_flee(&mut self) {
        if self.tick % 16 == 3 {
            if self.tick < 16 {
                self.all_put_down();
            } else {
                let all: Vec<Id> = self.entities.iter().filter(|e| matches!(e.kind, Kind::Settler(_))).map(|e| e.id).collect();
                for id in all {
                    self.set_free(id);
                }
            }
        }
        let all: Vec<(Id, (u32, u8))> = self.mil.fleeing.iter().map(|(&id, &f)| (id, f)).collect();
        for (id, (uid, walks)) in all {
            self.flee(id, uid, walks);
        }
    }

    fn flee(&mut self, id: Id, uid: u32, mut walks: u8) {
        let Some(e) = self.entities.get(id).filter(|e| e.alive && e.uid == uid) else {
            self.mil.fleeing.remove(&id);
            return;
        };
        let (pos, owner, land) = (e.pos, e.owner, self.world.owner_at(e.pos));
        if walks & STAYS != 0 {
            if walks == STAYS | land && self.is_civilian(id).is_some() {
                return;
            }
            walks = 0;
        }
        // (in the middle of a step he goes on to its end)
        if self.step_left(id).is_some() {
            return;
        }
        let on_his_way = self.entities.settler(id).is_some_and(|s| s.home == 0 && matches!(s.activity, Activity::GoTo { enter: false, .. }));
        if land == owner {
            self.mil.fleeing.remove(&id);
            if on_his_way {
                self.release_settler(id);
            }
            return;
        }
        if on_his_way {
            return;
        }
        if self.is_civilian(id).is_none() {
            // (somebody has work for him after all)
            self.mil.fleeing.remove(&id);
            return;
        }
        let goal = if walks < WALKS { self.next_walk(pos, owner) } else { None };
        let Some((to, flags)) = goal else {
            self.kill_entity(id, 0);
            return;
        };
        self.mil.fleeing.insert(id, (uid, walks + 1));
        self.start_activity(id, Activity::GoTo { to, enter: false });
        if let Some(s) = self.entities.settler_mut(id) {
            s.walker.go(to, flags);
        }
    }

    /// The first cell of his own land that he can walk to, or any cell not far away.
    fn next_walk(&mut self, pos: Pos, owner: u8) -> Option<(Pos, u32)> {
        let sector = self.tiling().sector(&self.world, pos);
        let around = |s: &crate::grid::SpiralEntry| pos.offset(s.dx.into(), s.dy.into());
        let reached = |g: &Game, c: Pos| g.world.inside(c) && g.tiling().sector(&g.world, c) == sector;
        let home = Spiral::get().up_to(HOME).iter().map(around).find(|&c| self.world.owner_at(c) == owner && reached(self, c));
        if let Some(c) = home {
            return Some((c, 0));
        }
        (0..LOOKS).find_map(|_| {
            let entry = self.rng.modulo(ANYWHERE) as usize;
            let c = around(&Spiral::get().entries[entry]);
            reached(self, c).then_some((c, wflag::CLOSE_ENOUGH))
        })
    }
}
