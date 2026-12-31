// SPDX-License-Identifier: GPL-3.0-or-later

//! Where woodcutters and foresters stand. A woodcutter wants the trees in front of his door, or he
//! walks around his hut every time. A forester belongs between two woodcutters and needs free ground
//! below him, so that both cut what he plants.

use crate::order::b;
use crate::place::{Land, places};
use crate::view::View;
use wusel_game::game::Game;
use wusel_game::grid::Pos;
use wusel_game::nature::Search;

/// As far apart, in fields, those are who share one piece of wood.
const BESIDE: i32 = 11;
/// Wall to wall: 7 fields is the least there can be.
const WALL: i32 = 9;
/// Woodcutters for each forester.
const CUTTERS: i32 = 2;

fn near(v: &View, btype: u16, p: Pos, reach: i32) -> impl Iterator<Item = Pos> {
    v.houses.iter().filter(move |h| h.btype == btype && h.pos.dist(p) <= reach).map(|h| h.pos)
}

/// Foresters around who still need a woodcutter.
fn lonely(v: &View, p: Pos) -> i32 {
    near(v, b::FORESTER, p, BESIDE).filter(|f| (near(v, b::WOODCUTTER, *f, BESIDE).count() as i32) < CUTTERS).count() as i32
}

/// A first look at a place for a woodcutter. None: no wood there.
pub fn cutter(g: &Game, v: &View, land: &Land, p: Pos) -> Option<i32> {
    let (planted, cut) = (near(v, b::FORESTER, p, BESIDE).count() as i32, near(v, b::WOODCUTTER, p, 14).count() as i32);
    let trees = land.trees(p) + 40 * planted - 15 * cut;
    (trees >= 6 || bare(g, v)).then(|| trees.min(140) * 2 + row(v, b::FORESTER, p) + 80 * lonely(v, p).min(1) + ends_row(v, p) * 200 - crowd(v, p) - way(v, p))
}

/// The same in earnest: how quickly he brings the logs that stand there now, with his way from the door.
pub fn cutter_works(g: &Game, v: &View, p: Pos, center: (i32, i32), good: i32) -> Option<i32> {
    let e = g.expected_at(v.player, b::WOODCUTTER, p, center)?;
    // (what is planted beside him stands there only later)
    let door = p.offset(center.0, center.1);
    let now = e.percent() as i32 * 5 + e.left.min(40) as i32 * 3 + crate::areas::fertile(g, door, 8) * 6;
    // The first ones stand at a wood that is there already, and are left out until there is a good
    // place. Whoever comes later may live on what a forester beside him plants.
    let least = if bare(g, v) {
        0
    } else if v.count(b::WOODCUTTER) < 2 {
        // (the little wood that is there already is enough for the first two)
        6
    } else if (v.count(b::WOODCUTTER) as i32) < 3 {
        good
    } else if ends_row(v, p) > 0 {
        4
    } else {
        good / 2
    };
    (e.left as i32 >= least).then_some(now)
}

pub fn forester(g: &Game, v: &View, land: &Land, p: Pos) -> Option<i32> {
    // (only wall to wall with a woodcutter: before that there is no good place for him)
    if !bare(g, v) && near(v, b::WOODCUTTER, p, WALL).next().is_none() {
        return None;
    }
    let others = near(v, b::FORESTER, p, 10).map(|q| (10 - q.dist(p)) * 12).sum::<i32>();
    Some(300 + row(v, b::WOODCUTTER, p) + 60 * between(v, p) + land.trees(p).min(30) * 2 - land.rocks(p) / 4 - others - way(v, p))
}

/// Woodcutters beside him that have no forester yet, as many as he can feed.
fn between(v: &View, p: Pos) -> i32 {
    let free = near(v, b::WOODCUTTER, p, BESIDE).filter(|c| near(v, b::FORESTER, *c, BESIDE).next().is_none());
    (free.count() as i32).min(CUTTERS)
}

pub fn forester_works(g: &Game, v: &View, p: Pos, center: (i32, i32), radius: i32) -> Option<i32> {
    let middle = p.offset(center.0, center.1);
    let n = places(g, v.eco, middle, radius, Search::TreeSeedPos);
    (n >= 40).then_some(n.min(200) + 60 * between(v, p))
}

/// Woodcutter, forester, woodcutter: wall to wall and side by side, so that all look down on the same
/// ground.
fn row(v: &View, other: u16, p: Pos) -> i32 {
    let beside = near(v, other, p, 14).map(|q| (14 - q.dist(p)) * 2 - (q.y - p.y).abs() * 3).max();
    beside.unwrap_or(0).max(0) * 8
}

/// 1: the place beside a forester who has only one woodcutter so far.
fn ends_row(v: &View, p: Pos) -> i32 {
    let waits = |f: &Pos| (near(v, b::WOODCUTTER, *f, WALL).count() as i32) < CUTTERS;
    i32::from(near(v, b::FORESTER, p, WALL).any(|f| waits(&f)))
}

/// There is no wood anywhere, and no tower has brought any either: then it is grown in the open.
pub fn bare(g: &Game, v: &View) -> bool {
    g.tick > 5 * 60 * crate::SECOND && v.count(b::WOODCUTTER) < 2
}

/// A tree takes the room of twenty fields, and one woodcutter cuts what grows on two hundred. Whoever
/// stands nearer to another than a row of woodcutter, forester, woodcutter is wide takes his trees away.
fn crowd(v: &View, p: Pos) -> i32 {
    let apart = 16;
    near(v, b::WOODCUTTER, p, apart).map(|q| apart - q.dist(p)).sum::<i32>() * 40
}

/// The logs are carried to the sawmill, or as long as there is none to the town.
fn way(v: &View, p: Pos) -> i32 {
    let mills = v.houses.iter().filter(|h| h.btype == b::SAWMILL).map(|h| h.pos.dist(p)).min();
    3 * mills.unwrap_or_else(|| v.base.dist(p))
}
