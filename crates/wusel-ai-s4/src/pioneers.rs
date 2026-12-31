// SPDX-License-Identifier: GPL-3.0-or-later

//! Pioneers take the land no tower gets: a piece of mountain with ore, or a road over the mountain, so
//! that a tower can be built behind it. RobS4's rule: only where the plan needs land, and only where a
//! tower cannot stand or is not worth it.

use serde::{Deserialize, Serialize};
use crate::SECOND;
use crate::order::b;
use crate::view::View;
use wusel_game::game::{Command, Game};
use wusel_game::grid::{Pos, Spiral};
use wusel_game::ids::{good, settler};
use wusel_game::specialists::PIONEER;

/// They take the land so far around their goal: enough for a mine and the way to it.
const AROUND: usize = 7;

#[derive(Default, Serialize, Deserialize)]
pub struct Pioneers {
    asked: u32,
    /// Where they were sent last, and when.
    sent: Option<(Pos, u32)>,
}

impl Pioneers {
    /// The next field of the road from its own land to `goal` that is nobody's, and then those around the goal.
    pub fn next(g: &Game, v: &View, goal: Pos) -> Option<Pos> {
        let mine = |p: Pos| g.world.inside(p) && g.world.owner_at(p) == v.player;
        let open = |p: Pos| g.world.inside(p) && g.world.owner_at(p) == 0 && g.world.ground[g.world.idx(p)] >> 4 != 0;
        // (from the nearest field of the land the town lives on)
        let from = (0..g.world.owner.len()).step_by(3).filter(|i| g.world.owner[*i] == v.player).map(|i| g.world.pos(i)).filter(|p| g.eco_of(*p) == v.eco).min_by_key(|p| (p.dist(goal), p.y, p.x))?;
        let steps = from.dist(goal).max(1);
        let at = |a: i32, b: i32, k: i32| a + ((b - a) * k * 2 + steps).div_euclid(steps * 2);
        let road = (0..=steps).map(|k| Pos::new(at(from.x, goal.x, k), at(from.y, goal.y, k)));
        let around = || Spiral::get().up_to(AROUND).iter().map(|e| goal.offset(e.dx.into(), e.dy.into()));
        // (RobS4, 31 December: first the spot itself, until a mine fits there, then a thin line to its own land)
        let fits = around().filter(|p| mine(*p)).any(|p| [b::GOLDMINE, b::IRONMINE, b::COALMINE].iter().any(|t| g.check_build(v.player, *t, p).is_some()));
        let spot = || around().find(|p| open(*p));
        let line = || road.clone().rev().find(|p| open(*p));
        if fits { line().or_else(spot) } else { spot().or_else(line) }
    }

    pub fn look(&mut self, g: &Game, v: &View, goal: Option<Pos>, orders: &mut Vec<Command>) {
        let all: Vec<_> = g.entities.of(v.player).filter(|e| e.alive && e.owner == v.player && g.on_map(e.id)).filter(|e| g.entities.settler(e.id).is_some_and(|s| s.stype == PIONEER)).collect();
        let idle: Vec<_> = all.iter().filter(|e| g.entities.settler(e.id).is_some_and(|s| s.is_idle())).map(|e| e.id).collect();
        let to = goal.and_then(|p| Self::next(g, v, p));
        let Some(to) = to else {
            // (their shovels are for the diggers again)
            if !idle.is_empty() && self.sent.is_none_or(|s| s.1 + 120 * SECOND < g.tick) {
                orders.push(Command::DismissSpecialists { player: v.player, ids: idle });
            }
            return;
        };
        let want = 4;
        if all.len() < want && self.asked + 15 * SECOND < g.tick {
            self.asked = g.tick;
            let more = (want - all.len()).min(v.has(good::SHOVEL) as usize) as i16;
            if more > 0 {
                orders.push(Command::WantSpecialists { player: v.player, stype: PIONEER, delta: more });
            } else if v.diggers > 8 && g.players[usize::from(v.player) - 1].want_diggers >= 0 {
                // (a digger gives his shovel back)
                orders.push(Command::WantSpecialists { player: v.player, stype: settler::DIGGER, delta: -((want - all.len()).min(2) as i16) });
            }
        }
        if !idle.is_empty() {
            self.sent = Some((to, g.tick));
            orders.push(Command::MoveSpecialists { player: v.player, ids: idle, to });
        }
    }
}
