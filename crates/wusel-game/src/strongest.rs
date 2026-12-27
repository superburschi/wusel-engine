// SPDX-License-Identifier: GPL-3.0-or-later

//! The strongest soldiers near by for a tower: who they are ([`Game::post`]), and the orders that
//! bring them in and weaker ones out ([`Filling`]). They are ordinary orders, one after the other,
//! so whoever gives them (a player's screen, a computer player) changes nothing for the others in
//! a match, and nothing of it is kept in the state.

use std::cmp::Reverse;

use crate::entity::Id;
use crate::game::{Command, Game};
use crate::military::{TowerOp, level, warrior_type, wt};

/// How far a tower looks for soldiers when it calls them itself.
pub const REACH: i32 = 80;
/// So long (ticks) an order may take until it is seen, in a network match too.
const ANSWER: u32 = 100;
/// So long all who are sent out may take: one leaves every 15 ticks.
const LEAVING: u32 = 400;
/// After this time it is given up, whatever happens.
const LONGEST: u32 = 12_000;

/// Who is in a tower and who could be. Swordsmen are kind 0, bowmen kind 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    /// Places for each kind.
    pub room: [usize; 2],
    /// Who is in it, in the order of the places; whoever is sent out is the last one.
    pub inside: [Vec<Id>; 2],
    /// So many are on their way to it.
    pub coming: usize,
    /// Those near by who would be among the best, the strongest first.
    pub better: [Vec<Id>; 2],
    /// Somebody the tower would call is in a group, on a march or in a fight, and shall stay there.
    pub busy: bool,
    /// Those inside for whom a better one is near.
    pub weak: [Vec<Id>; 2],
}

/// What is to be done next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    Call(Vec<Id>),
    /// Of this kind only the first `left` stay.
    Out { kind: usize, left: usize },
}

impl Game {
    /// What a soldier is worth: his level, then his health.
    pub fn strength_of(&self, id: Id) -> (u8, i32) {
        let level = self.entities.settler(id).map_or(0, |s| level(s.stype));
        (level, self.settler_hp(id).map_or(0, |hp| hp.0))
    }

    /// In no group, not on his way, not in a fight.
    fn at_leisure(&self, id: Id) -> bool {
        let Some(owner) = self.entities.get(id).map(|e| e.owner) else { return false };
        let groups = self.mil.players.get(usize::from(owner).wrapping_sub(1)).map_or(&[][..], |p| &p.groups);
        self.unit(id).is_some_and(|u| {
            u.free() && u.dest.is_none() && u.queue.is_empty() && u.patrol.is_none() && u.target == 0 && u.attack_until == 0 && u.spell.is_none()
        }) && !groups.iter().any(|g| g.contains(&id))
    }

    /// The best soldiers for a finished tower, from those in it and those near by, without `except`.
    pub fn post(&self, tower: Id, except: &[Id]) -> Option<Post> {
        let e = self.entities.get(tower).filter(|e| e.alive)?;
        let t = self.mil.towers.get(&tower).filter(|t| t.uid == e.uid)?;
        let info = self.building_info(e.tribe, self.entities.building(tower)?.btype)?;
        let flag = e.pos.offset(info.flag.0, info.flag.1);
        let sector = self.tiling().sector(&self.world, flag);
        let kind_of = |id: Id| match warrior_type(self.entities.settler(id)?.stype) {
            wt::SWORD => Some(0),
            wt::BOW => Some(1),
            _ => None,
        };
        let mut post = Post {
            room: [false, true].map(|top| t.top.iter().filter(|t| **t == top).count()),
            inside: Default::default(),
            coming: 0,
            better: Default::default(),
            busy: false,
            weak: Default::default(),
        };
        for (&s, &top) in t.slots.iter().zip(&t.top).filter(|(s, _)| **s != 0) {
            post.inside[usize::from(top)].push(s);
        }
        let mut near: [Vec<(Id, i32)>; 2] = Default::default();
        for (&id, u) in self.mil.units.iter().filter(|(id, _)| self.unit(**id).is_some()) {
            if u.building == tower && !u.inside && !u.guard {
                post.coming += 1;
            }
            let (Some(s), Some(kind)) = (self.entities.get(id), kind_of(id)) else { continue };
            let far = s.pos.dist(e.pos);
            if !u.free() || s.owner != e.owner || far >= REACH || !self.on_map(id) || self.tiling().sector(&self.world, s.pos) != sector {
                continue;
            }
            if !self.at_leisure(id) {
                post.busy = true;
            } else if !except.contains(&id) {
                near[kind].push((id, far));
            }
        }
        for kind in 0..2 {
            // (of two who are as strong, the one who is in it already stays)
            let inside = post.inside[kind].iter().map(|&id| (Reverse(self.strength_of(id)), -1, id));
            let near = near[kind].iter().map(|&(id, far)| (Reverse(self.strength_of(id)), far, id));
            let mut all: Vec<_> = inside.chain(near).collect();
            all.sort_unstable();
            all.truncate(post.room[kind]);
            post.better[kind] = all.iter().filter(|a| a.1 >= 0).map(|a| a.2).collect();
            post.weak[kind] = post.inside[kind].iter().copied().filter(|id| all.iter().all(|a| a.2 != *id)).collect();
        }
        Some(post)
    }
}

impl Post {
    /// The next step; none if nothing gets better. The last one always stays: he leaves only when
    /// there is one of the other kind. `may_leave`: nobody is sent out with enemies about.
    pub fn next(&self, may_leave: bool) -> Option<Next> {
        for kind in (0..2).filter(|_| may_leave) {
            let alone = self.inside[1 - kind].is_empty();
            if alone && !self.better[1 - kind].is_empty() {
                continue; // (that one comes first)
            }
            let weak = |id: &Id| self.weak[kind].contains(id);
            if let Some(left) = (usize::from(alone)..self.inside[kind].len()).find(|&i| weak(&self.inside[kind][i])) {
                return Some(Next::Out { kind, left });
            }
        }
        let places = |kind: usize| self.room[kind].saturating_sub(self.inside[kind].len() + self.coming);
        let kinds = (0..2).filter(|&k| places(k) > 0 && !self.better[k].is_empty());
        let kind = kinds.min_by_key(|&k| !self.inside[k].is_empty())?;
        Some(Next::Call(self.better[kind].iter().copied().take(places(kind)).collect()))
    }

    fn full(&self) -> bool {
        (0..2).all(|k| self.inside[k].len() >= self.room[k])
    }
}

/// The orders that change the soldiers a tower wants from `now` to `wish`, those for more first.
fn wishes(id: Id, now: [u8; 2], wish: [u8; 2]) -> impl Iterator<Item = Command> {
    let ops = [true, false].into_iter().flat_map(move |more| {
        (0..2u8).flat_map(move |kind| {
            let (now, wish) = (now[usize::from(kind)], wish[usize::from(kind)]);
            let n = if more { wish.saturating_sub(now) } else { now.saturating_sub(wish) };
            (0..n).map(move |_| if more { TowerOp::More { kind } } else { TowerOp::Less { kind } })
        })
    });
    ops.map(move |op| Command::TowerCommand { id, op })
}

/// A tower that is being filled with the strongest near by.
#[derive(Debug, Clone)]
pub struct Filling {
    pub tower: Id,
    uid: u32,
    owner: u8,
    since: u32,
    /// What was ordered last, and when.
    last: Option<(Next, u32)>,
    /// Those who did not come.
    refused: Vec<Id>,
    /// Nobody goes out: it did not work.
    stuck: bool,
    /// So many were wanted before.
    wish: [u8; 2],
}

impl Filling {
    /// None if it is no finished tower that has soldiers or could have them.
    pub fn new(g: &Game, tower: Id) -> Option<Self> {
        g.post(tower, &[])?;
        let e = g.entities.get(tower)?;
        let wish = g.mil.towers.get(&tower)?.wish;
        Some(Self { tower, uid: e.uid, owner: e.owner, since: g.tick, last: None, refused: Vec::new(), stuck: false, wish })
    }

    /// Whom it called last: they are not for another tower.
    pub fn called(&self) -> &[Id] {
        match &self.last {
            Some((Next::Call(ids), _)) => ids,
            _ => &[],
        }
    }

    /// What its owner has to order now, without those `taken` by other towers. Says whether it
    /// goes on after that.
    pub fn go_on(&mut self, g: &Game, taken: &[Id], orders: &mut Vec<Command>) -> bool {
        let Some(e) = g.entities.get(self.tower).filter(|e| e.alive && e.uid == self.uid && e.owner == self.owner) else { return false };
        let (Some(post), Some(t)) = (g.post(self.tower, &[]), g.mil.towers.get(&self.tower)) else { return false };
        match &self.last {
            Some((Next::Call(ids), at)) => {
                let comes = |id: &Id| g.unit(*id).is_some_and(|u| u.building == self.tower);
                if !ids.iter().all(comes) {
                    if g.tick < at + ANSWER {
                        return true;
                    }
                    self.refused.extend(ids.iter().copied().filter(|id| !comes(id)));
                }
            }
            Some((Next::Out { kind, left }, at)) if post.inside[*kind].len() > *left => {
                if g.tick < at + LEAVING {
                    return true;
                }
                self.stuck = true;
            }
            _ => {}
        }
        self.last = None;
        let over = g.tick >= self.since + LONGEST;
        // (whoever is on his way comes first; the soldier in the door goes back in)
        if (post.coming > 0 || t.guard != 0) && !over {
            return true;
        }
        let except = [&self.refused, taken].concat();
        let post = if except.is_empty() { post } else { g.post(self.tower, &except).unwrap_or(post) };
        let inside = [0, 1].map(|k| post.inside[k].len() as u8);
        match post.next(!self.stuck && !g.besieged(self.tower)).filter(|_| !over) {
            Some(next) => {
                match &next {
                    Next::Call(ids) => orders.push(Command::MoveUnits { player: self.owner, ids: ids.clone(), to: e.pos, flags: 0 }),
                    Next::Out { kind, left } => {
                        let mut wish = [0, 1].map(|k| t.wish[k].max(inside[k]));
                        wish[*kind] = *left as u8;
                        orders.extend(wishes(self.tower, t.wish, wish));
                    }
                }
                self.last = Some((next, g.tick));
                true
            }
            None => {
                // Whoever becomes a soldier later fills what is left, unless the tower would call
                // those who shall stay where they are.
                let room = post.room.map(|n| n as u8);
                if post.full() || !post.busy {
                    if t.wish != room {
                        orders.push(Command::TowerCommand { id: self.tower, op: TowerOp::Fill });
                    }
                } else {
                    let wish = [0, 1].map(|k| t.wish[k].max(inside[k]).max(self.wish[k]).min(room[k]));
                    orders.extend(wishes(self.tower, t.wish, wish));
                }
                false
            }
        }
    }
}
