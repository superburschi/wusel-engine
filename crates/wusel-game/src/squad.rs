//! Squad leaders and leader/follower walking: every 45 ticks a squad
//! leader re-forms his primary control group around his next waypoint;
//! while walking he waits for followers that fall far behind.

use crate::entity::Id;
use crate::game::Game;
use crate::grid::{Pos, Spiral};
use crate::military::{Mode, SQUAD_LEADER, warrior_type, wt};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Re-forming period (ticks).
pub const REFORM_TICKS: u32 = 45;
/// Longest pause of a leader per walking order (ticks; deadlock guard,
/// our choice).
const MAX_PAUSE: u32 = 90;
/// So far a squad leader helps (cells), with [`crate::agreed::LEADER_AROUND`].
pub const AROUND: usize = 10;
/// So near his fighters have to be that he lets them go first.
const BEHIND: usize = 6;
/// So many steps behind them he stands.
const STEPS: i32 = 4;

/// State of a squad leader with a group.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Leader {
    pub uid: u32,
    /// The group has been formed at least once (since it last changed).
    pub formed: bool,
    /// Group members (incl. the leader) when last formed.
    pub members: Vec<Id>,
    /// The leader's recorded waypoint.
    pub waypoint: Option<Pos>,
    /// Ticks paused for the current waypoint.
    pub paused: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Squads {
    pub leaders: BTreeMap<Id, Leader>,
}

/// Integer square root (floor).
fn isqrt(v: usize) -> usize {
    let mut r = 0;
    while (r + 1) * (r + 1) <= v {
        r += 1;
    }
    r
}

/// `floor(0.75·√n + 3)` = `3 + floor(√(9n) / 4)`.
pub fn radius(n: usize) -> i32 {
    3 + (isqrt(9 * n) / 4) as i32
}

impl Game {
    /// Those of the owner of `id` who stand so near to him and are `one`, the nearest first.
    fn around<'a>(&'a self, id: Id, steps: usize, one: impl Fn(u16) -> bool + 'a) -> impl Iterator<Item = Id> + 'a {
        let who = self.entities.get(id).map(|e| (e.pos, e.owner));
        who.into_iter().flat_map(move |(pos, _)| Spiral::get().up_to(steps).iter().map(move |s| pos.offset(s.dx.into(), s.dy.into()))).filter(|c| self.world.inside(*c)).map(|c| self.world.map_obj[self.world.idx(c)]).filter(move |o| {
            let own = self.entities.get(*o).is_some_and(|x| x.alive && who.is_some_and(|w| w.1 == x.owner));
            *o != id && own && self.entities.settler(*o).is_some_and(|x| one(x.stype))
        })
    }

    /// Somebody of the owner of `id` stands so near to him who is `one`.
    fn stands_around(&self, id: Id, steps: usize, one: impl Fn(u16) -> bool) -> bool {
        self.around(id, steps, one).next().is_some()
    }

    fn men_around(&self, id: Id, one: impl Fn(u16) -> bool) -> Vec<Id> {
        self.around(id, AROUND, one).collect()
    }

    /// With [`crate::agreed::LEADER_AROUND`]: a squad leader is near enough to help `id`.
    pub(crate) fn led_from_near(&self, id: Id) -> bool {
        !self.is_leader(id) && self.stands_around(id, AROUND, |t| t == SQUAD_LEADER)
    }

    /// With the same: a squad leader among fighters leaves the enemies to them, unless one stands beside him.
    pub(crate) fn stays_behind(&self, id: Id) -> bool {
        self.tweaks.agreed.leader_around()
            && self.is_leader(id)
            && self.stands_around(id, BEHIND, |t| matches!(warrior_type(t), wt::SWORD | wt::BOW))
    }

    /// With the same: whom those around him are fighting.
    pub(crate) fn fought_around(&self, id: Id) -> Option<Id> {
        let men = self.men_around(id, |t| matches!(warrior_type(t), wt::SWORD | wt::BOW));
        men.into_iter().filter_map(|m| self.unit(m)).map(|u| u.target.max(u.attack_target)).find(|t| *t != 0 && self.entities.get(*t).is_some_and(|e| e.alive))
    }

    /// The same: where he goes while an enemy at `foe` is near, behind the bowmen around him or, if there are none,
    /// behind the swordsmen. `None` if he stands there already or has nobody.
    pub(crate) fn place_behind(&self, id: Id, foe: Pos) -> Option<Pos> {
        let own = self.entities.get(id)?.pos;
        let men = [wt::BOW, wt::SWORD].map(|kind| self.men_around(id, |t| warrior_type(t) == kind));
        let men: Vec<Pos> = men.iter().find(|m| !m.is_empty())?.iter().filter_map(|m| self.entities.get(*m)).map(|e| e.pos).collect();
        let n = men.len() as i32;
        let middle = Pos::new(men.iter().map(|p| p.x).sum::<i32>() / n, men.iter().map(|p| p.y).sum::<i32>() / n);
        let far = middle.dist(foe).max(1);
        if own.dist(foe) >= far + STEPS / 2 {
            return None;
        }
        let aim = middle.offset((middle.x - foe.x) * STEPS / far, (middle.y - foe.y) * STEPS / far);
        let sector = self.tiling().sector(&self.world, own);
        let near = Spiral::get().up_to(STEPS as usize).iter().map(|s| aim.offset(s.dx.into(), s.dy.into()));
        near.into_iter().find(|&c| self.world.inside(c) && self.world.free(c) && self.tiling().sector(&self.world, c) == sector)
    }

    /// The primary group of squad leader `id` (the one group he is in).
    pub fn leader_group(&self, id: Id) -> Option<Vec<Id>> {
        let owner = self.entities.get(id)?.owner;
        self.mil
            .players
            .get(owner.wrapping_sub(1) as usize)?
            .groups
            .iter()
            .find(|g| g.contains(&id))
            .cloned()
    }

    fn is_leader(&self, id: Id) -> bool {
        self.unit(id).is_some()
            && self
                .entities
                .settler(id)
                .is_some_and(|s| s.stype == SQUAD_LEADER)
    }

    /// Every 45 ticks: re-form the groups of all squad leaders.
    pub fn squads_tick(&mut self) {
        if self.tick % REFORM_TICKS != 0 {
            return;
        }
        // (whoever helps everybody around him has no group that keeps to him)
        if self.tweaks.agreed.leader_around() {
            self.squads.leaders.clear();
            return;
        }
        // leaders with groups, in id order
        let mut found: Vec<(Id, Vec<Id>)> = Vec::new();
        for p in &self.mil.players {
            for g in &p.groups {
                if let Some(&l) = g.iter().find(|&&m| self.is_leader(m)) {
                    if g.len() > 1 {
                        found.push((l, g.clone()));
                    }
                }
            }
        }
        found.sort_by_key(|f| f.0);
        let ids: Vec<Id> = found.iter().map(|f| f.0).collect();
        self.squads.leaders.retain(|id, _| ids.contains(id));
        for (l, members) in found {
            self.reform(l, &members);
        }
    }

    /// One re-forming of leader `l`'s group.
    fn reform(&mut self, l: Id, members: &[Id]) {
        let tick = self.tick;
        let Some(e) = self.entities.get(l) else {
            return;
        };
        let (lpos, uid) = (e.pos, e.uid);
        let Some(lu) = self.unit(l).cloned() else {
            return;
        };
        if !lu.free() || lu.spell.is_some() || !self.on_map(l) {
            return;
        }
        let rec = self.squads.leaders.entry(l).or_default();
        if rec.uid != uid || rec.members != members {
            *rec = Leader {
                uid,
                members: members.to_vec(),
                ..Default::default()
            };
        }
        // the leader's own waypoint
        if let Some(d) = lu.dest {
            if rec.waypoint != Some(d) {
                rec.paused = 0;
            }
            rec.waypoint = Some(d);
        } else if let Some(w) = rec.waypoint {
            if lpos.dist(w) < 3 {
                rec.waypoint = None;
            } else if lu.target == 0
                && lu.attack_until == 0
                && self.tiling().sector(&self.world, lpos) == self.tiling().sector(&self.world, w)
            {
                // walking finished away from the waypoint: re-plan to it
                let u = self.unit_mut(l).unwrap();
                u.dest = Some(w);
                if u.mode == Mode::Idle {
                    u.mode = Mode::AttackMove;
                }
                self.heed(l);
            }
        }
        let first = !self.squads.leaders[&l].formed;
        let n = members.len();
        let center = self.unit(l).and_then(|u| u.dest).unwrap_or(lpos);
        let slots = self.group_slots(center, n);
        let r = radius(n);
        let mode = if lu.mode == Mode::Forced {
            Mode::Forced
        } else {
            Mode::AttackMove
        };
        let mut k = 0;
        for &m in members {
            if m == l {
                continue;
            }
            k += 1;
            let slot = slots[k % slots.len()];
            let Some(mp) = self.entities.get(m).map(|e| e.pos) else {
                continue;
            };
            let Some(mu) = self.unit(m) else {
                continue;
            };
            if !mu.free() || mu.spell.is_some() || !self.on_map(m) {
                continue;
            }
            let cur = mu.dest.unwrap_or(mp);
            if !first && (cur.dist(lpos) <= r || cur.dist(slot) <= r) {
                continue;
            }
            let attacking = mu.attack_until != 0;
            let u = self.unit_mut(m).unwrap();
            u.dest = Some(slot);
            u.queue.clear();
            u.patrol = None;
            u.mode = mode;
            u.target = 0;
            u.chasing = false;
            u.next_full = tick;
            self.break_blow(m);
            self.sent_on(m);
            if !attacking {
                self.heed(m);
            }
        }
        if let Some(rec) = self.squads.leaders.get_mut(&l) {
            rec.formed = true;
        }
    }

    /// a walking leader pauses while more than a quarter of his
    /// followers are still walking far behind him.
    pub(crate) fn leader_waits(&mut self, id: Id) -> bool {
        let Some(rec) = self.squads.leaders.get(&id) else {
            return false;
        };
        if rec.paused >= MAX_PAUSE || !rec.formed {
            return false;
        }
        let members = rec.members.clone();
        let Some(lpos) = self.entities.get(id).map(|e| e.pos) else {
            return false;
        };
        let n = members.len();
        let far = radius(n) + 2;
        let behind = members
            .iter()
            .filter(|&&m| m != id)
            .filter(|&&m| {
                self.unit(m).is_some_and(|u| u.dest.is_some() && !u.inside)
                    && self.entities.get(m).is_some_and(|e| e.pos.dist(lpos) > far)
                    && self.entities.settler(m).is_some_and(|s| {
                        !matches!(
                            s.walker.state,
                            crate::walk::State::Idle
                                | crate::walk::State::Failed
                                | crate::walk::State::Arrived
                        )
                    })
            })
            .count();
        if behind * 4 > n - 1 {
            if let Some(r) = self.squads.leaders.get_mut(&id) {
                r.paused += 4;
            }
            return true;
        }
        false
    }
}
