// SPDX-License-Identifier: GPL-3.0-or-later

//! Signs over the own houses of Settlers IV that stand still or are served first (option
//! `house_signs`), see [`wusel_players::signs`].

use std::collections::HashMap;

use wusel_game::entity::{Id, Kind, PileRole};
use wusel_game::game::Game;
use wusel_game::grid::Pos;
use wusel_game::idle::Idle;
use wusel_players::signs::{self, AT_ONCE, ROOM, Sign, Watch, Which};

use super::{Gpu, Scene, landscape, to_screen};
use crate::sprite::SpriteRef;

/// The middle of a sign is so far above a house's point, in land pixels.
const ABOVE: f32 = 26.0;

#[derive(Default)]
pub struct Signs {
    watch: Watch<Id>,
    /// Which one, and how many pixels wide.
    pictures: HashMap<(Sign, u32), SpriteRef>,
}

/// What a tower lacks.
fn soldiers(g: &Game, id: Id) -> Option<Sign> {
    let wish = g.mil.towers.get(&id)?.wish;
    let (inside, ordered) = g.tower_counts(id);
    let there = [0, 1].map(|k| inside[k] + ordered[k]);
    match there {
        [0, 0] => Some(Sign::NoSoldier),
        [swords, bows] => (swords < wish[0] || bows < wish[1]).then_some(Sign::MoreSoldiers),
    }
}

fn sign(g: &Game, id: Id, which: Which) -> Option<Sign> {
    let b = g.entities.building(id)?;
    if !b.working {
        return which.of(Some(Sign::Stopped), false);
    }
    let reason = soldiers(g, id).or_else(|| g.why_idle(id).and_then(|why| match why {
        Idle::Stopped => Some(Sign::Stopped),
        Idle::NoCarrier => Some(Sign::NoWorker),
        Idle::NoTool(tool) => Some(Sign::NoTool(tool)),
        Idle::NoGoods(goods) => goods.first().copied().map(Sign::Missing),
        Idle::Hungry => {
            let food = b.piles.iter().filter_map(|&p| g.entities.pile(p)).find(|p| p.role == PileRole::Deliver);
            food.map(|p| Sign::Missing(p.good))
        }
        Idle::NoRoom | Idle::Enough => Some(Sign::Full),
        Idle::NothingFound | Idle::Empty => Some(Sign::Nothing),
        Idle::NoOrders => Some(Sign::NoOrders),
        // somebody is on the way there, or nothing is wrong
        Idle::NoWorker | Idle::NoPatients => None,
    }));
    // (a house that is finished keeps the mark without using it)
    which.of(reason, b.priority && b.site.is_some())
}

/// The buildings of a player that lack something, the oldest first: those where nothing changes by
/// itself (nobody to work there, no tool, no soldier), and only if there are none of them those that
/// wait for a good or for more soldiers, as many do for a moment.
fn needy(g: &Game, player: u8) -> Vec<(u32, Id, Pos)> {
    let own = g.entities.iter().filter(|e| e.alive && e.owner == player && matches!(e.kind, Kind::Building(_)));
    let (mut badly, mut waiting) = (Vec::new(), Vec::new());
    for e in own {
        match sign(g, e.id, Which::All) {
            Some(Sign::NoWorker | Sign::NoTool(_) | Sign::NoSoldier) => badly.push((e.uid, e.id, e.pos)),
            Some(Sign::Missing(_) | Sign::MoreSoldiers) => waiting.push((e.uid, e.id, e.pos)),
            _ => {}
        }
    }
    let mut all = if badly.is_empty() { waiting } else { badly };
    all.sort_unstable();
    all
}

impl Scene {
    /// The next building that lacks something, with its page, which says what.
    pub(super) fn next_needy(&mut self) -> bool {
        let g = self.session.game();
        let all = needy(g, self.player);
        let open = self.ui.building_shown().and_then(|id| g.entities.get(id)).map(|e| e.uid);
        let from = open.or(self.hand.house.map(|h| h.0)).unwrap_or(0);
        let Some(next) = all.iter().find(|e| e.0 > from).or(all.first()) else {
            self.ui.push_state(tr!("ui-nothing-lacks"));
            return true;
        };
        let btype = g.entities.building(next.1).map_or(0, |b| b.btype);
        self.go_on_from(from, btype, all, false)
    }

    pub(super) fn draw_house_signs(&mut self, gpu: &Gpu, (w, h): (u32, u32)) {
        let which = crate::table::house_signs().or_all(self.hand.signs);
        let Some(side) = signs::side(self.zoom(), self.enlarged).filter(|_| which != Which::None && self.viewer() == Some(self.player)) else {
            self.house_signs.watch.clear();
            return;
        };
        let g = self.session.game();
        let camera = self.over_land(w, h);
        let place = |p: Pos| {
            let at = landscape::point_pos(p.x as u32, p.y as u32, g.world.height[g.world.idx(p)]);
            to_screen(&camera, w, h, [at[0], at[1] - ABOVE])
        };
        let in_view = |p: Pos| {
            let [x, y] = place(p);
            (0.0..w as f32).contains(&x) && (0.0..h as f32).contains(&y)
        };
        let own = g.entities.iter().filter(|e| e.alive && e.owner == self.player && matches!(e.kind, Kind::Building(_)) && in_view(e.pos));
        let seen: Vec<Id> = own.map(|e| e.id).collect();
        self.house_signs.watch.look(&seen, AT_ONCE, |id| sign(g, id, which));
        let all: Vec<([f32; 2], Sign)> = self.house_signs.watch.iter().filter_map(|(id, sign)| Some((place(g.entities.get(id)?.pos), sign))).collect();
        // (made as large as they are seen)
        let wide = side as f32 / self.enlarged;
        for ([x, y], sign) in all {
            let rect = [(x - wide / 2.0).round(), (y - wide / 2.0).round(), wide, wide];
            // (all that show a good are alike without it)
            let key = match sign {
                Sign::NoTool(_) => Sign::NoTool(0),
                Sign::Missing(_) => Sign::Missing(0),
                s => s,
            };
            let atlas = &mut self.sprites.atlas;
            let make = || atlas.add(&gpu.device, &gpu.queue, side, side, &key.picture(side), [0.0; 2]);
            let ground = *self.house_signs.pictures.entry((key, side)).or_insert_with(make);
            self.ui_batch.push_rect(&ground, rect, [255; 4]);
            if let Some(good) = sign.good() {
                let room = wide * ROOM;
                let inner = [rect[0] + (wide - room) / 2.0, rect[1] + (wide - room) / 2.0, room, room];
                let picture = self.ui.good_picture((&gpu.device, &gpu.queue), &mut self.sprites, &mut self.sets, good);
                crate::guise::into_frame(&mut self.ui_batch, &picture, inner);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::many::tests::with;
    use super::*;
    use wusel_game::game::Command;
    use wusel_game::ids::building;

    /// Nobody can take it back there any more: the house has no button for it.
    #[test]
    fn a_finished_house_is_no_longer_the_first_one() {
        let Some((mut g, ids)) = with(&[(building::STORAGEAREA, false)]) else { return };
        g.step(&[(1, Command::SitePriority { id: ids[0] })]);
        assert_eq!(sign(&g, ids[0], Which::All), Some(Sign::First));
        g.entities.building_mut(ids[0]).unwrap().site = None;
        assert!(g.entities.building(ids[0]).unwrap().priority);
        assert_ne!(sign(&g, ids[0], Which::All), Some(Sign::First));
    }

    /// Whoever lacks a worker comes before all who only wait for goods; what the player has stopped
    /// lacks nothing, and neither does a building site.
    #[test]
    fn the_buildings_that_lack_something() {
        let houses = [(building::SAWMILL, true), (building::SAWMILL, true), (building::STORAGEAREA, false)];
        let Some((mut g, ids)) = with(&houses) else { return };
        let found = |g: &Game| needy(g, 1).into_iter().map(|e| e.1).collect::<Vec<Id>>();
        let of = |g: &Game, s: fn(Sign) -> bool| {
            ids.iter().copied().filter(|id| sign(g, *id, Which::All).is_some_and(s)).collect::<Vec<Id>>()
        };
        for _ in 0..40 {
            for _ in 0..50 {
                g.step(&[]);
            }
            let badly = of(&g, |s| matches!(s, Sign::NoWorker | Sign::NoTool(_) | Sign::NoSoldier));
            let waiting = of(&g, |s| matches!(s, Sign::Missing(_) | Sign::MoreSoldiers));
            let mut there = found(&g);
            there.retain(|id| ids.contains(id));
            assert!(there == badly || (badly.is_empty() && (there == waiting || there.is_empty())), "{there:?}: {badly:?}, {waiting:?}");
            assert!(!there.contains(&ids[2]), "a site");
        }
        g.step(&ids[..2].iter().map(|&id| (1, Command::SetWorking { id, on: false })).collect::<Vec<_>>());
        assert!(found(&g).iter().all(|id| !ids.contains(id)), "stopped");
        assert!(needy(&g, 2).iter().all(|e| !ids.contains(&e.1)), "of somebody else");
    }
}
