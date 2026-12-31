// SPDX-License-Identifier: GPL-3.0-or-later

//! What the player has: counted once a second, for all departments.

use crate::order::b;
use wusel_game::entity::{Id, Kind, PileRole};
use wusel_game::game::Game;
use wusel_game::grid::Pos;
use wusel_game::ids::{good, settler};

/// One of its houses or building sites.
#[derive(Debug, Clone)]
pub struct House {
    pub id: Id,
    pub uid: u32,
    pub btype: u16,
    pub pos: Pos,
    pub built: bool,
    /// Somebody works there, or is on his way.
    pub manned: bool,
    /// Of a site: boards and stones that still have to be brought from the stores.
    pub lacks: [u32; 2],
    /// Of a site: the ground still to be levelled.
    pub to_level: u32,
    /// Of a home: people who are still to come out.
    pub inside: u32,
    /// Of a site: its material comes before that of others.
    pub first: bool,
}

pub struct View {
    pub player: u8,
    pub tribe: u8,
    /// Where its town is, and the part of the land its people get to from there.
    pub base: Pos,
    pub eco: u32,
    pub houses: Vec<House>,
    pub carriers: u32,
    pub idle: u32,
    pub diggers: u32,
    pub idle_diggers: u32,
    pub builders: u32,
    pub geologists: u32,
    /// Soldiers with nothing to do.
    pub free_soldiers: u32,
    pub stock: Vec<u32>,
    /// By the type of the settler: those who have learned something and have no house to work in.
    pub jobless: Vec<u32>,
}

impl View {
    pub fn of(g: &Game, player: u8) -> View {
        let mut v = View {
            player,
            tribe: g.tribe_of(player),
            base: g.players[usize::from(player) - 1].start,
            eco: 0,
            houses: Vec::new(),
            carriers: 0,
            idle: 0,
            diggers: 0,
            idle_diggers: 0,
            builders: 0,
            geologists: 0,
            free_soldiers: 0,
            stock: vec![0; good::COUNT],
            jobless: vec![0; 256],
        };
        for e in g.entities.of(player).filter(|e| e.alive && e.owner == player) {
            match &e.kind {
                Kind::Settler(s) => match s.stype {
                    settler::CARRIER => {
                        v.carriers += 1;
                        v.idle += u32::from(s.is_idle());
                    }
                    settler::DIGGER => {
                        v.diggers += 1;
                        v.idle_diggers += u32::from(s.is_idle());
                    }
                    settler::BUILDER => v.builders += 1,
                    wusel_game::specialists::GEOLOGIST => v.geologists += 1,
                    t if wusel_game::military::is_unit(t) && g.on_map(e.id) => v.free_soldiers += u32::from(g.unit(e.id).is_some_and(|u| u.free())),
                    t if s.is_idle() && s.home == 0 => v.jobless[usize::from(t)] += 1,
                    _ => {}
                },
                Kind::Pile(p) if matches!(p.role, PileRole::Storage | PileRole::Anywhere | PileRole::Trade | PileRole::Production) => {
                    v.stock[usize::from(p.good)] += u32::from(p.available());
                }
                Kind::Building(x) => {
                    let mut h = House {
                        id: e.id,
                        uid: e.uid,
                        btype: x.btype,
                        pos: e.pos,
                        built: x.site.is_none(),
                        manned: x.worker != 0,
                        lacks: [0; 2],
                        to_level: 0,
                        inside: x.to_release.into(),
                        first: x.priority,
                    };
                    if let Some(s) = &x.site {
                        for k in 0..2 {
                            let there = g.entities.pile(s.piles[k]).map_or(0, |p| u32::from(p.amount) + u32::from(p.coming));
                            h.lacks[k] = u32::from(s.cost[k]).saturating_sub(u32::from(s.consumed[k]) + there);
                        }
                        h.to_level = s.level_left;
                    }
                    v.houses.push(h);
                }
                _ => {}
            }
        }
        // (its start may be a rock or a house: the land of the town is where a flag of it stands)
        let doors = v.houses.iter().filter_map(|h| {
            let flag = g.building_info(v.tribe, h.btype)?.flag;
            Some(g.eco_of(h.pos.offset(flag.0, flag.1)))
        });
        let mut seen = std::collections::BTreeMap::<u32, usize>::new();
        doors.for_each(|eco| *seen.entry(eco).or_default() += 1);
        v.eco = seen.into_iter().max_by_key(|x| (x.1, std::cmp::Reverse(x.0))).map_or_else(|| g.eco_of(v.base), |x| x.0);
        v
    }

    pub fn count(&self, btype: u16) -> usize {
        self.houses.iter().filter(|h| h.btype == btype).count()
    }

    pub fn built(&self, btype: u16) -> usize {
        self.houses.iter().filter(|h| h.btype == btype && h.built).count()
    }

    pub fn sites(&self) -> impl Iterator<Item = &House> {
        self.houses.iter().filter(|h| !h.built)
    }

    pub fn has(&self, good: u8) -> u32 {
        self.stock[usize::from(good)]
    }

    /// Carriers that are left when every house has its people.
    pub fn spare(&self) -> i32 {
        let empty = |h: &&House| !h.manned && !b::HOMES.contains(&h.btype) && !crate::place::is_tower(h.btype) && h.btype != b::BARRACKS;
        self.idle as i32 - self.houses.iter().filter(empty).count() as i32
    }

    /// The middle of its buildings of these kinds.
    pub fn middle(&self, of: &[u16]) -> Option<Pos> {
        let (mut x, mut y, mut n) = (0, 0, 0);
        for h in self.houses.iter().filter(|h| of.contains(&h.btype)) {
            (x, y, n) = (x + h.pos.x, y + h.pos.y, n + 1);
        }
        (n > 0).then(|| Pos::new(x / n, y / n))
    }

    /// Of a kind of which one is enough: homes of all sizes are homes.
    pub fn homes(&self) -> impl Iterator<Item = &House> {
        self.houses.iter().filter(|h| b::HOMES.contains(&h.btype))
    }
}
