// SPDX-License-Identifier: GPL-3.0-or-later

//! The stones: how many the stonecutters are going to bring, when one more is needed, and what he is
//! worth at a place. RobS4's rule: boards are never to lie about, stones may; so the next stonecutter
//! comes before the stones a minute fall below what the boards need.

use serde::{Deserialize, Serialize};
use crate::SECOND;
use crate::order::b;
use crate::rocks::{self, Cutter, P, Pick, Times};
use crate::view::View;
use wusel_game::game::Game;
use wusel_game::grid::Pos;
use wusel_game::ids::good;
use wusel_game::nature::Search;

/// From the order until he goes for the first stone, about.
const BUILDING: u32 = 120 * SECOND;
/// Heaps farther away from him than this do not matter to anybody.
const NEAR: i32 = 45;

#[derive(Default, Serialize, Deserialize)]
pub struct Quarry {
    pub made: u32,
    heaps: Vec<(P, u8)>,
    there: Vec<Cutter>,
}

impl Quarry {
    pub fn of(g: &Game, v: &View) -> Quarry {
        let world = &g.world;
        let heap = |i: usize| g.stands_at(i) >> 4 == 6;
        let mut heaps = Vec::new();
        for i in (0..world.owner.len()).filter(|i| heap(*i)) {
            let p = world.pos(i);
            // (he stands beside it; where only another heap is in the way, that one is gone some day)
            let beside = p.offset(rocks::WORK.0, rocks::WORK.1);
            let hidden = || world.inside(beside) && world.owner_at(beside) == v.player && blocked_by_heap(g, beside);
            if g.search_target_ok(Search::Stone, p, v.eco) || hidden() {
                heaps.push(((p.x, p.y), (g.stands_at(i) & 15).max(1)));
            }
        }
        let there = v.houses.iter().filter(|h| h.btype == b::STONECUTTER).map(|h| {
            let area = g.entities.building(h.id).map_or((0, 0), |x| x.work_center);
            Cutter { at: (h.pos.x, h.pos.y), area, from: if h.manned { 0 } else if h.built { 20 * SECOND } else { BUILDING }, follow: true }
        });
        Quarry { made: g.tick, heaps, there: there.collect() }
    }

    fn near(&self, at: &[P]) -> Vec<(P, u8)> {
        self.heaps.iter().filter(|h| at.iter().any(|p| rocks::dist(*p, h.0) <= NEAR)).copied().collect()
    }

    /// Stones a minute between these two minutes from now.
    pub fn rate(&self, from: u32, to: u32) -> f64 {
        if self.there.is_empty() {
            return 0.;
        }
        let at: Vec<P> = self.there.iter().map(|c| c.at).collect();
        let all = rocks::replay(&self.near(&at), &self.there, &Times::default(), Pick::Game, f64::from(to) * rocks::MINUTE);
        let n = rocks::sums(&all, None, &[f64::from(from), f64::from(to)]);
        (n[1] - n[0]) as f64 / f64::from(to - from)
    }

    /// How many more stones there are until these minutes with one more stonecutter at `p`.
    pub fn gain(&self, p: Pos, minutes: u32) -> i32 {
        let new = Cutter { at: (p.x, p.y), area: (0, 0), from: BUILDING, follow: true };
        let mates: Vec<Cutter> = self.there.iter().filter(|c| rocks::dist(c.at, new.at) <= 2 * NEAR).copied().collect();
        rocks::gain(&self.near(&[new.at]), &mates, new, f64::from(minutes))
    }

    /// The stones a minute the town is going to use up: about as many as boards, and those come from the
    /// trees of its woodcutters.
    pub fn need(v: &View) -> f64 {
        let cutters = v.count(b::WOODCUTTER).min(3 * v.count(b::SAWMILL)) as f64;
        cutters * f64::from(140) / 100.
    }

    /// Whether the next stonecutter should be ordered now.
    pub fn short(&self, v: &View) -> bool {
        let store = f64::from((v.has(good::STONE) as i32 - 10).max(0)) / 8.;
        let mines = v.built(b::STONEMINE) as f64;
        self.rate(3, 7) + store + mines < Quarry::need(v)
    }
}

fn blocked_by_heap(g: &Game, p: Pos) -> bool {
    (-2..=2).flat_map(|y| (-2..=2).map(move |x| p.offset(x, y))).any(|q| g.world.inside(q) && g.stands_at(g.world.idx(q)) >> 4 == 6)
}
