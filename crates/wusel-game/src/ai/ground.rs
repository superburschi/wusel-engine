//! Ground that farms and foresters need for themselves: a clever computer player looks for places where it is
//! free and builds everything else beside it. Workshops, houses and barracks can stand anywhere; the land at
//! the foot of a mountain is for mines, smelters and smiths.

use super::eco::{EcoAi, Entry, b};
use crate::entity::Kind;
use crate::game::Game;
use crate::grid::{Pos, Spiral};
use crate::nature::Search as Seek;

/// One cell of so many is looked at.
const PART: usize = 3;
/// What speaks against a place on such ground: as much as 200 cells of way.
const IN_THE_WAY: i64 = 2000;
/// A place with this share of the free fields a farm could have, in percent, is as good as one with more.
const ENOUGH: i64 = 70;
/// So near a mountain is its foot.
const FOOT: usize = 14;

/// What a farm looks for where it sows, plants or puts its hives.
pub(super) fn field(btype: u16) -> Option<Seek> {
    Some(match btype {
        b::GRAINFARM => Seek::GrainSeedPos,
        b::VINEYARD => Seek::VineSeedPos,
        b::AGAVEFARM => Seek::AgaveSeedPos,
        b::BEEKEEPER => Seek::HiveSeedPos,
        b::SUNFLOWERFARM => Seek::SunflowerSeedPos,
        _ => return None,
    })
}

fn radius(g: &Game, player: u8, btype: u16) -> i32 {
    super::info(g, g.tribe_of(player), btype).map_or(10, |i| i.working_area_radius.clamp(4, 30))
}

/// The ground that is taken, by the houses that need it.
#[derive(Debug, Clone, Default)]
pub struct Kept(Vec<(Pos, i32, u16)>);

impl Kept {
    /// What speaks against this building at this place.
    pub(super) fn in_the_way(&self, btype: u16, at: Pos) -> i64 {
        let minds = |of: u16| match btype {
            // (they cut down what he plants)
            b::WOODCUTTER => of != b::FORESTER,
            // (several of them plant the same wood)
            b::FORESTER => of != b::FORESTER,
            _ => true,
        };
        if self.0.iter().any(|&(c, r, of)| minds(of) && c.dist(at) <= r) { IN_THE_WAY } else { 0 }
    }
}

impl EcoAi {
    /// The ground its farms and foresters have, and those that are planned or being built.
    pub(super) fn kept_ground(&self, g: &Game, player: u8) -> Kept {
        // (a forester works in a wide area: the heart of it is enough)
        let own = |t: u16, at: Pos| (field(t).is_some() || t == b::FORESTER).then(|| (at, radius(g, player, t).min(9), t));
        let there = g.entities.of(player).filter(|e| e.alive).filter_map(|e| if let Kind::Building(x) = &e.kind { own(x.btype, e.pos) } else { None });
        let planned = self.entries.iter().filter_map(|(_, e)| if let Entry::Site(s) = e { own(s.btype, s.pos) } else { None });
        Kept(there.chain(planned).collect())
    }
}

/// How good a place is for a farm: the more free fields there are around it the better, and near what it
/// belongs to.
pub(super) fn worth_for_fields(g: &Game, player: u8, btype: u16, pos: Pos, near: Pos) -> i64 {
    let Some(seek) = field(btype) else { return 0 };
    let (x, y) = g.first_work_center(player, btype).unwrap_or_default();
    let (middle, eco) = (pos.offset(x, y), g.eco_of(pos));
    let cells = || Spiral::get().up_to(radius(g, player, btype) as usize).iter().step_by(PART);
    let free = cells().map(|e| middle.offset(e.dx.into(), e.dy.into())).filter(|c| g.search_target_ok(seek, *c, eco)).count() as i64;
    let share = (100 * free / cells().count().max(1) as i64).min(ENOUGH);
    let way = if near == Pos::new(0, 0) { 0 } else { i64::from(pos.dist(near)) };
    if free == 0 { 0 } else { (2560 * share / ENOUGH - way - beside_mountains(g, pos)).max(1) }
}

/// The fields of rivers in the wood of a forester around a place, up to as many as he needs places for trees: whoever
/// plants there fills the banks, and nobody gets to the water any more.
pub(super) fn river_around(g: &Game, at: Pos) -> i64 {
    /// (the heart of a wood)
    const WOOD: usize = 10;
    (PART * rivers(g, at, WOOD, PART)).min(60) as i64
}

/// What speaks against a place right beside a river for whoever has nothing to do there.
pub(super) fn at_a_river(g: &Game, at: Pos) -> i64 {
    /// As much as ten cells of way.
    const BANK: i64 = 100;
    if rivers(g, at, 4, 1) > 0 { BANK } else { 0 }
}

/// Of the cells so near one in `step` is looked at: how many of these are a river.
fn rivers(g: &Game, at: Pos, reach: usize, step: usize) -> usize {
    let cells = Spiral::get().up_to(reach).iter().step_by(step).map(|e| at.offset(e.dx.into(), e.dy.into()));
    cells.filter(|c| g.world.inside(*c) && g.world.ground[g.world.idx(*c)] >> 4 == 6).count()
}

/// What speaks against a place at the foot of a mountain for whoever only needs land.
pub(super) fn beside_mountains(g: &Game, pos: Pos) -> i64 {
    let around = Spiral::get().up_to(FOOT).iter().step_by(2 * PART).map(|e| pos.offset(e.dx.into(), e.dy.into()));
    let (mut all, mut rock) = (0, 0);
    for c in around.filter(|c| g.world.inside(*c)) {
        all += 1;
        rock += i64::from(g.world.ground[g.world.idx(c)] >> 4 == 2);
    }
    12 * 100 * rock / i64::max(all, 1)
}
