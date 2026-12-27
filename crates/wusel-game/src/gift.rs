//! Goods and people for nothing: what a computer player may be allowed as a
//! cheat (`wusel_match::ai::Cheat`). The match gives them on every machine
//! alike. They appear beside the player's first building; what finds no room
//! is lost.

use crate::entity::{Kind, PileRole};
use crate::game::Game;
use crate::grid::{Pos, Spiral};
use crate::ids::{good, settler};
use crate::military::{DARK_TRIBE, bt};
use crate::world::{flag, ground};

/// What comes in turn: mostly what buildings are made of.
const GOODS: [u8; 12] = [
    good::BOARD,
    good::STONE,
    good::BOARD,
    good::FISH,
    good::STONE,
    good::BOARD,
    good::IRONBAR,
    good::COAL,
    good::BREAD,
    good::STONE,
    good::BOARD,
    good::MEAT,
];
/// What somebody who begins with more gets, in turn: things to build with, and tools, for which
/// there is no smith for a long time.
const AT_START: [u8; 20] = [
    good::BOARD,
    good::STONE,
    good::HAMMER,
    good::BOARD,
    good::STONE,
    good::SHOVEL,
    good::BOARD,
    good::STONE,
    good::BOARD,
    good::FISH,
    good::STONE,
    good::PICKAXE,
    good::BOARD,
    good::STONE,
    good::BREAD,
    good::BOARD,
    good::IRONBAR,
    good::STONE,
    good::COAL,
    good::AXE,
];
/// And of five people so many carry; one digs, one builds.
const CARRIERS: u16 = 3;
/// Swordsman and bowman of the first level.
const SOLDIERS: [u16; 3] = [29, 29, 32];
/// As far as things are put, in rings of cells.
const FAR: usize = 24;

impl Game {
    /// Different things at different times, the same on every machine.
    fn gift_turn(&self) -> usize {
        (self.tick / 14) as usize
    }

    /// Where gifts arrive; `None`: the player has nothing left.
    fn gift_place(&self, player: u8) -> Option<Pos> {
        if player == 0 || usize::from(player) > self.players.len() || self.defeated(player) {
            return None;
        }
        let first = || self.entities.of(player).find(|e| e.alive && e.owner == player && matches!(&e.kind, Kind::Building(b) if b.site.is_none()));
        self.ai_pick_base(player).or_else(|| first().map(|e| e.pos))
    }

    pub fn gift_goods(&mut self, player: u8, amount: u16) {
        let Some(at) = self.gift_place(player) else { return };
        // (the Dark Tribe builds without any)
        if self.dark_playable(player) {
            // it pays with mana
            if let Some(p) = self.player_mut(player) {
                p.mana += u32::from(amount);
                p.mana_total += u32::from(amount);
            }
            return;
        }
        if self.tribe_of(player) == DARK_TRIBE {
            return;
        }
        let turn = self.gift_turn();
        for n in 0..usize::from(amount) {
            self.put_gift(player, at, GOODS[(turn + n) % GOODS.len()]);
        }
    }

    /// Somebody begins with so much more than the others.
    pub fn gift_start(&mut self, player: u8, goods: u16, people: u16, soldiers: u16) {
        let Some(at) = self.gift_place(player) else { return };
        if self.tribe_of(player) == DARK_TRIBE {
            self.gift_goods(player, goods);
        } else {
            for n in 0..usize::from(goods) {
                self.put_gift(player, at, AT_START[n % AT_START.len()]);
            }
            for n in 0..people {
                let who = match n % 5 {
                    n if n < CARRIERS => settler::CARRIER,
                    n if n == CARRIERS => settler::DIGGER,
                    _ => settler::BUILDER,
                };
                self.gift_person(player, who);
            }
            if let Some(p) = self.player_mut(player) {
                p.beds += u32::from(people);
            }
        }
        self.gift_soldiers(player, soldiers);
    }

    /// Somebody begins with a finished large tower instead of his first small one, at its very place if
    /// the ground allows it, with a swordsman in it; whoever was in the small one stands beside it.
    /// `false`: there is no place for it, his people have none, or he begins with something larger.
    pub fn gift_tower(&mut self, player: u8) -> bool {
        let Some(at) = self.gift_place(player).filter(|_| self.tribe_of(player) != DARK_TRIBE) else { return false };
        let small = |e: &&crate::entity::Entity| e.alive && matches!(&e.kind, Kind::Building(b) if b.site.is_none() && b.btype == bt::SMALL_TOWER);
        let Some(first) = self.entities.of(player).filter(small).min_by_key(|e| (e.pos.dist(at), e.id)).map(|e| (e.id, e.pos)) else { return false };
        // (also on a map that forbids building it)
        let forbidden = std::mem::take(&mut self.forbidden);
        let stands = self.instead_of(player, first);
        self.forbidden = forbidden;
        stands
    }

    /// A large tower instead of the small one `first`.
    fn instead_of(&mut self, player: u8, first: (crate::entity::Id, Pos)) -> bool {
        // (looked for while the small one stands: without a place for the other it stays)
        let mut around = Spiral::get().up_to(FAR).iter().map(|e| first.1.offset(e.dx.into(), e.dy.into()));
        let Some(beside) = around.find(|&c| self.world.inside(c) && self.can_place_script(player, bt::BIG_TOWER, c, true)) else {
            return false;
        };
        // (nobody sees it fall: it never stood there)
        let falls = self.falls.len();
        self.destroy_military(first.0, false);
        self.falls.truncate(falls);
        // (the goods of the start lie close around it: they make room and come back beside the large one)
        let goods = self.clear_for(player, bt::BIG_TOWER, first.1);
        let stands = [first.1, beside].into_iter().any(|at| self.script_building_at(player, bt::BIG_TOWER, at, true) != 0);
        for (good, amount) in goods {
            (0..amount).for_each(|_| self.put_gift(player, first.1, good));
        }
        stands
    }

    /// Takes goods and trees away from where the house is to stand. The goods.
    fn clear_for(&mut self, player: u8, btype: u16, at: Pos) -> Vec<(u8, u8)> {
        let Some(info) = self.building_info(self.tribe_of(player), btype) else { return Vec::new() };
        let mut ground: Vec<Pos> = [&info.footprint, &info.block, &info.repelling].into_iter().flat_map(|m| crate::build::cells(&info, m, at)).filter(|&c| self.world.inside(c)).collect();
        ground.sort_unstable_by_key(|c| (c.y, c.x));
        ground.dedup();
        for &c in &ground {
            if self.object_reach(self.world.deco[self.world.idx(c)]) > 0 {
                self.remove_object(c);
            }
        }
        let piles = self.piles_on(&ground);
        self.carriers_let_go(&piles, false);
        let goods = piles.iter().filter_map(|&id| self.entities.pile(id)).map(|p| (p.good, p.amount)).collect();
        piles.into_iter().for_each(|id| self.remove_pile(id));
        goods
    }

    fn put_gift(&mut self, player: u8, at: Pos, good: u8) {
        for e in Spiral::get().up_to(FAR) {
            let c = at.offset(e.dx as i32, e.dy as i32);
            if !self.world.inside(c) || self.world.owner_at(c) != player {
                continue;
            }
            let i = self.world.idx(c);
            if let Some(pile) = self.entities.pile_mut(self.world.pile[i]) {
                if pile.role == PileRole::Anywhere && pile.good == good && pile.amount + pile.coming < 8 {
                    pile.amount += 1;
                    return;
                }
                continue;
            }
            let closed = flag::BLOCKED | flag::BUILDING | flag::DIG | flag::WORK | flag::REPELLING;
            let free = self.world.deco[i] == 0 && self.world.map_obj[i] == 0 && self.world.flags[i] & closed == 0;
            // every third cell: people have to get through
            if free && (c.x + c.y) % 3 == 0 && !ground::is_water(self.world.ground[i]) {
                self.create_pile(c, good, 1, PileRole::Anywhere, 0);
                return;
            }
        }
    }

    pub fn gift_soldiers(&mut self, player: u8, amount: u16) {
        let turn = self.gift_turn();
        for n in 0..usize::from(amount) {
            let Some(id) = self.gift_person(player, SOLDIERS[(turn + n) % SOLDIERS.len()]) else { return };
            self.make_unit(id);
        }
    }

    pub fn gift_settlers(&mut self, player: u8, amount: u16) {
        for _ in 0..amount {
            if self.gift_person(player, settler::CARRIER).is_none() {
                return;
            }
        }
    }

    fn gift_person(&mut self, player: u8, kind: u16) -> Option<crate::entity::Id> {
        let at = self.gift_place(player)?;
        if self.settler_total(player) >= self.settler_limit() {
            return None;
        }
        let cell = self.free_cell_near(at)?;
        self.spawn_settler(player, kind, cell)
    }
}
