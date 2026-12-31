// SPDX-License-Identifier: GPL-3.0-or-later

//! Ground that is kept free, and houses that belong together: the field before every grain farm, the
//! stores for gold ore, and the store right below the barracks.

use crate::groups::Groups;
use crate::order::b;
use crate::view::View;
use wusel_game::game::{Command, Game};
use wusel_game::grid::{Pos, Spiral};
use wusel_game::ids::good;
use wusel_game::nature::Search;

/// The field of a farm reaches so far around its middle. Nobody else builds there.
pub const FIELD: i32 = 5;
/// The middle of a farm's field, seen from the house. (Measured: with this one the grain stays within 4 fields, with the
/// game's own it spreads over 8, for the same yield.)
pub const GRAIN_MIDDLE: (i32, i32) = (2, 7);

/// So many fields a farmer can sow around this middle, up to the 14 he keeps busy. No two of them lie side by side,
/// and none beside the house itself.
pub fn sowable(g: &Game, eco: u32, middle: Pos, house: &[Pos]) -> usize {
    let mut found: Vec<Pos> = Vec::new();
    for e in Spiral::get().up_to(4).iter() {
        let p = middle.offset(e.dx.into(), e.dy.into());
        if found.len() < 14 && g.search_target_ok(Search::GrainSeedPos, p, eco) && !found.iter().chain(house).any(|q| q.dist(p) <= 1) {
            found.push(p);
        }
    }
    found.len()
}

/// What the store below the barracks keeps, so that nobody has to walk for a soldier.
const FOR_SOLDIERS: [u8; 4] = [good::GOLDBAR, good::SWORD, good::BOW, good::ARMOR];
/// A store this near to barracks belongs to them.
const BELONGS: i32 = 16;

/// The middles of the fields of all its farms, also of those that are still being built.
pub fn fields(g: &Game, v: &View) -> Vec<Pos> {
    let usual = GRAIN_MIDDLE;
    let farms = v.houses.iter().filter(|h| h.btype == b::FARM);
    farms
        .map(|h| {
            let c = g.entities.building(h.id).map(|x| x.work_center).filter(|_| h.built).unwrap_or(usual);
            h.pos.offset(c.0, c.1)
        })
        .collect()
}

/// Fields of other houses that would stand in the field of a farm with this middle; its own does not count.
pub fn in_the_grain(g: &Game, v: &View, middle: Pos, own: Option<u32>) -> usize {
    let near = v.houses.iter().filter(|h| Some(h.uid) != own && h.pos.dist(middle) < FIELD + 14);
    near.filter(|h| g.building_info(v.tribe, h.btype).is_some_and(|i| i.footprint.cells(i.hotspot).any(|c| h.pos.offset(c.0, c.1).dist(middle) < FIELD + 1))).count()
}

/// The place for a store directly below barracks at `p`, as near as there is room.
pub fn below(g: &Game, v: &View, groups: &Groups, p: Pos) -> Option<Pos> {
    let (barracks, store) = (g.building_info(v.tribe, b::BARRACKS)?, g.building_info(v.tribe, b::STORE)?);
    let cells: Vec<(i32, i32)> = store.footprint.cells(store.hotspot).collect();
    let theirs: Vec<Pos> = barracks.footprint.cells(barracks.hotspot).map(|c| p.offset(c.0, c.1)).collect();
    let flag = p.offset(barracks.flag.0, barracks.flag.1);
    let mut all: Vec<(i32, Pos)> = Vec::new();
    for dy in 3..=13 {
        // (straight below on the screen is half a field to the right in each row)
        for dx in dy / 2 - 4..=dy / 2 + 4 {
            let q = p.offset(dx, dy);
            let mine = |c: Pos| store.footprint.cells(store.hotspot).any(|d| q.offset(d.0, d.1) == c);
            if !theirs.iter().any(|c| mine(*c)) && !mine(flag) {
                all.push((dy * 10 + (2 * dx - dy).abs() * 3, q));
            }
        }
    }
    all.sort_unstable_by_key(|x| (x.0, x.1.y, x.1.x));
    all.into_iter().map(|x| x.1).find(|q| !groups.covered(&cells, *q) && !groups.on_grain(&cells, *q) && g.check_build(v.player, b::STORE, *q).is_some_and(|c| c.level <= 12))
}

/// The barracks of this store.
fn barracks_of(v: &View, store: Pos) -> bool {
    v.houses.iter().any(|h| h.btype == b::BARRACKS && h.pos.dist(store) <= BELONGS && h.pos.y < store.y)
}

/// Barracks that have no store below them yet.
pub fn without_store(v: &View) -> Option<Pos> {
    let has = |p: Pos| v.houses.iter().any(|s| s.btype == b::STORE && s.pos.dist(p) <= BELONGS && p.y < s.pos.y);
    v.houses.iter().filter(|h| h.btype == b::BARRACKS).map(|h| h.pos).find(|p| !has(*p))
}

/// Stores for the gold ore: all that do not belong to barracks.
pub fn gold_stores(v: &View) -> usize {
    v.houses.iter().filter(|h| h.btype == b::STORE && !barracks_of(v, h.pos)).count()
}

/// Every store takes in only what it is for.
pub fn fill(g: &Game, v: &View, orders: &mut Vec<Command>) {
    for h in v.houses.iter().filter(|h| h.btype == b::STORE && h.built) {
        let Some(x) = g.entities.building(h.id) else { continue };
        let takes: &[u8] = if barracks_of(v, h.pos) { &FOR_SOLDIERS } else { &[good::GOLDORE] };
        for good in 1..good::ORIGINAL as u8 {
            let (now, on) = (x.accept & (1 << good) != 0, takes.contains(&good));
            if now != on {
                orders.push(Command::SetStorageAccept { id: h.id, good, on });
            }
        }
    }
}

/// The field of the river that a waterworks at `p` fetches its water from, seen from the house, and the
/// ticks of one round.
pub fn water(g: &Game, v: &View, p: Pos) -> Option<(u32, (i32, i32))> {
    let river = Spiral::get().up_to(14).iter().map(|e| (i32::from(e.dx), i32::from(e.dy))).filter(|d| {
        let c = p.offset(d.0, d.1);
        g.world.inside(c) && g.world.ground[g.world.idx(c)] >> 4 == 6
    });
    // (they come sorted by their distance: the shortest round goes to one of the nearest)
    river.take(24).filter_map(|d| g.expected_at(v.player, b::WATERWORKS, p, d).filter(|e| e.ticks > 0 && e.left > 0).map(|e| (e.ticks, d))).min()
}
