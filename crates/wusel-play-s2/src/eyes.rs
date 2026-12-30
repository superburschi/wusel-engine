// Copyright (C) 2005 - 2021 Settlers Freaks (sf-team at siedler25.org)
//
// Ported from s25client (https://github.com/Return-To-The-Roots/s25client), commit ae98f3f488e6
//
// SPDX-License-Identifier: GPL-3.0-or-later AND GPL-2.0-or-later

//! What one player sees of the state, as a [`Scene`] the view draws.
//!
//! The land stays from picture to picture and is compared with the state a
//! part at a time: what is near the views in every game frame, the whole map
//! about once a second. Things (houses, trees, people) are put together anew
//! for every picture, but only those near the view.
//!
//! Nothing here depends on the notes of the rules, so a state that was
//! replaced shows up correctly after [`Eyes::look_everywhere`].

use crate::coming::{self, Fighter};
use crate::doing::{self, Act, Now};
use crate::names;
use crate::terrain::Terrain;
use wusel_formats_s2::content::MapPicture;
use wusel_formats_s2::content::map::{CUT_FIELD, STUMP};
use wusel_gpu::Camera;
use wusel_s2::State;
use wusel_s2::animals::{Animal, AnimalState};
use wusel_s2::appearance::FightAct;
use wusel_s2::arena::ObjId;
use wusel_s2::buildings::military::Border;
use wusel_s2::campaign::HUMAN;
use wusel_s2::data::BuildingType;
use wusel_s2::catapults::Stone;
use wusel_s2::data;
use wusel_s2::buildings::{Building, Site};
use wusel_s2::figures::builder::BuilderState;
use wusel_s2::figures::carrier::CarrierState;
use wusel_s2::figures::{Figure, Phase, Role};
use wusel_s2::flags::{Flag, FlagLook};
use wusel_s2::geometry::{Dir, Pt};
use wusel_s2::ground::Ground as _;
use wusel_s2::nature::{Crop, FieldState, Trace, TreeState};
use wusel_s2::object::{Kind, Walk};
use wusel_s2::pile::{BUILDING_STEPS, PileState};
use wusel_s2::visibility::{Fog as Knows, Seen};
use wusel_s2::world::RoadLook;
use wusel_view_s2::look::*;
use wusel_view_s2::scene::{Edges, Fog, Grid, Land, Player, RoadKind, Scene, Thing, Way, What};
use wusel_view_s2::view::Window;

use std::collections::BTreeSet;
use std::ops::Range;

/// In a match with another game, on its land.
#[derive(Clone, Debug, Default)]
pub struct Among {
    /// Land pixels by which each node is lifted.
    pub lift: Vec<f32>,
    /// The nodes that can be seen, if it is the other game's fog that counts.
    pub seen: Option<Vec<bool>>,
}

/// The whole land is compared with the state in so many game frames.
const SLICES: usize = 20;
/// Whoever keeps in mind what stands still is told all of it in so many pictures ([`Eyes::show_on`]), but in one
/// of no more than so many nodes, unless that would take too many of them.
const PICTURES: usize = 8;
const NODES: usize = 2048;
const SLOWEST: usize = 60;
/// What is near is compared with the state in so many of them, every so many rows in each. When that is most of the
/// land (seen from far above) it takes more of them, for about so many nodes in each, but not too many.
const NEAR: usize = 3;
const NEAR_NODES: usize = 3000;
const NEAR_SLOWEST: usize = 12;

pub struct Eyes {
    /// Whose eyes; nobody's see everything.
    pub player: Option<u8>,
    pub scene: Scene,
    /// The next slice of the land.
    slice: usize,
    /// Thrown stones the player can see, with the nodes they come from.
    stones: Vec<(Pt, Stone)>,
    /// Goes up when something changed that the small map shows.
    pub changes: u32,
    /// Then trees, stones and what guests own are left out: the other game draws them.
    among: Option<Among>,
    /// What stood on each node when it was looked at for [`Eyes::show_on`], and whether each picture has to be told of it.
    stood: Vec<(Option<ObjId>, bool)>,
    /// The nodes of which it has to
    always: BTreeSet<u32>,
    /// The next rows for it; `None`: everything.
    rows: Option<usize>,
    /// Which rows of what is near are next, of [`NEAR`] or more
    near: usize,
    /// The nodes this player sees now, if the match goes by another game's fog; what he remembers
    /// is still that of the state.
    sight: Option<Vec<bool>>,
}

impl Eyes {
    pub fn new(state: &State, terrain: &Terrain, players: Vec<Player>, player: Option<u8>) -> Self {
        let size = state.world.size();
        let mut land = Land::new(terrain.landscape, size.w, size.h, 0);
        if state.world.land.steep() {
            (land.grid, land.shift) = (Grid::FIRST, size.shift);
        }
        for (to, from) in land.terrains.iter_mut().zip(&terrain.triangles) {
            *to = *from;
        }
        let scene = Scene::new(land, players);
        let mut eyes = Self {
            player,
            scene,
            slice: 0,
            stones: Vec::new(),
            changes: 0,
            among: None,
            stood: Vec::new(),
            always: BTreeSet::new(),
            rows: None,
            near: 0,
            sight: None,
        };
        eyes.look_everywhere(state);
        eyes
    }

    /// The match is one with another game, and this is new of it.
    pub fn set_among(&mut self, state: &State, among: Among) {
        self.scene.land.edges = Edges::Leaning;
        self.scene.land.lift.clone_from(&among.lift);
        let Some(old) = self.among.replace(among) else { return self.look_everywhere(state) };
        let seen = |a: &Option<Among>, i: usize| a.as_ref()?.seen.as_ref()?.get(i).copied();
        let old = Some(old);
        for (i, p) in state.world.size().points().enumerate() {
            if seen(&old, i) != seen(&self.among, i) {
                self.node(state, p);
            }
        }
    }

    /// What this player sees by the other game's fog; `None`: what the state says.
    pub fn set_sight(&mut self, state: &State, sight: Option<Vec<bool>>) {
        let old = std::mem::replace(&mut self.sight, sight);
        let seen = |s: &Option<Vec<bool>>, i: usize| s.as_ref()?.get(i).copied();
        for (i, p) in state.world.size().points().enumerate() {
            if seen(&old, i) != seen(&self.sight, i) {
                self.node(state, p);
            }
        }
    }

    /// Can this place be seen now?
    pub fn sees(&self, state: &State, p: Pt) -> bool {
        *self.knows(state, p) == Knows::Visible
    }

    /// Does the other game draw this?
    fn drawn_by_other(&self, state: &State, kind: &Kind) -> bool {
        self.among.is_some()
            && match kind {
                Kind::Tree(_) | Kind::Granite(_) => true,
                Kind::Building(b) => state.is_guest(b.node.player),
                Kind::Flag(f) => state.is_guest(f.node.player),
                _ => false,
            }
    }

    /// Reads the whole land anew.
    pub fn look_everywhere(&mut self, state: &State) {
        for p in state.world.size().points() {
            let i = state.world.index(p);
            self.scene.land.heights[i] = state.world.height(p);
            self.node(state, p);
        }
        self.scene.land.shade_all();
        self.stones(state);
        self.changes = self.changes.wrapping_add(1);
        self.rows = None;
    }

    /// Once per game frame: the next slice of the land and everything in the
    /// windows. ([`Eyes::show_on`] looks at what is near by itself.)
    pub fn look(&mut self, state: &State, windows: &[Window]) {
        let size = state.world.size();
        let count = size.count();
        let part = count.div_ceil(SLICES);
        let start = self.slice * part;
        for i in start.min(count)..(start + part).min(count) {
            self.compare(state, size.point(i));
        }
        self.slice = (self.slice + 1) % SLICES;
        self.stones(state);
        for window in windows {
            for p in nodes(&self.scene.land, window) {
                self.compare(state, p);
            }
        }
    }

    /// Seen from where they start or where they land. Not for every picture: this
    /// goes through all objects.
    fn stones(&mut self, state: &State) {
        let stone = |(_, object): (ObjId, &wusel_s2::object::Object)| match &object.kind {
            Kind::Stone(stone) => Some((object.pos, (**stone).clone())),
            _ => None,
        };
        let seen = |(from, stone): &(Pt, Stone)| {
            [*from, stone.node].iter().any(|&p| *self.knows(state, p) == Knows::Visible)
        };
        self.stones = state.objects().filter_map(stone).filter(seen).collect();
    }

    fn compare(&mut self, state: &State, p: Pt) {
        let height = state.world.height(p);
        let i = state.world.index(p);
        if self.scene.land.heights[i] != height {
            self.scene.land.heights[i] = height;
            self.scene.land.shade_around(p.x, p.y);
        }
        self.node(state, p);
    }

    /// What these eyes know of a node.
    pub fn knows<'a>(&self, state: &'a State, p: Pt) -> &'a Knows {
        if let Some(seen) = self.among.as_ref().and_then(|a| a.seen.as_ref()) {
            let sees = seen.get(state.world.index(p)).copied().unwrap_or(false);
            return if sees { &Knows::Visible } else { &Knows::Unseen };
        }
        let Some(player) = self.player else { return &Knows::Visible };
        let own = state.fog_with_allies(p, player);
        match self.sight.as_ref().map(|s| s.get(state.world.index(p)).copied().unwrap_or(false)) {
            Some(true) => &Knows::Visible,
            Some(false) if *own == Knows::Visible => &Knows::Unseen,
            _ => own,
        }
    }

    fn node(&mut self, state: &State, p: Pt) {
        let i = state.world.index(p);
        let (fog, owner, stones, roads) = match self.knows(state, p) {
            Knows::Unseen => (Fog::Unseen, 0, [0; 4], [RoadLook::None; 3]),
            Knows::Remembered(m) => (Fog::Seen, m.owner, m.stones, m.roads),
            Knows::Visible => {
                let stones = if self.scene.land.grid == Grid::FIRST {
                    posts(state, p)
                } else {
                    state.world.stones(p)
                };
                (Fog::Visible, state.world.owner(p), stones, state.world.roads(p))
            }
        };
        // (the other game has border stones for its own players)
        let others = |owner: u8| self.among.is_some() && owner != 0 && state.is_guest(owner - 1);
        let stones = stones.map(|s| if others(s) { 0 } else { s });
        let land = &mut self.scene.land;
        // The rules list the pieces of road in the view's order: east, south
        // east, south west.
        let roads = roads.map(road);
        if land.fog[i] != fog || land.owners[i] != owner || land.roads[i] != roads {
            self.changes = self.changes.wrapping_add(1);
        }
        land.fog[i] = fog;
        land.owners[i] = owner;
        land.stones[i] = stones;
        land.roads[i] = roads;
    }

    /// The things of the nodes in a window, for a picture at `now`.
    pub fn show(&mut self, state: &State, now: Now, window: &Window) {
        self.scene.time = now.ms();
        self.scene.things.clear();
        for p in nodes(&self.scene.land, window) {
            self.stands_at(state, now, p);
            self.moves_at(state, now, p);
        }
        self.shots(now);
    }

    /// The same for the whole map and for somebody who keeps in mind what stands there, like the picture in 3D: houses
    /// and flags, and in the windows `near` everything that moves; but of what stands still only that in some rows, in
    /// others for each picture. Which ones is the answer; after [`Eyes::forget`] it is all of them. No node may be in
    /// two windows, and none beyond the edge of the map. The land in the windows is compared with the state, too, and
    /// whatever is new there is told, within [`NEAR`] pictures (a few more if that is most of the land).
    pub fn show_on(&mut self, state: &State, now: Now, near: &[Window]) -> Range<usize> {
        let size = state.world.size();
        let (wide, high) = (usize::from(size.w), usize::from(size.h));
        self.stood.resize(size.count(), (None, false));
        let part = high.div_ceil((size.count() / NODES).clamp(PICTURES, SLOWEST)).max(1);
        let rows = self.rows.filter(|from| *from < high).map_or(0..high, |from| from..(from + part).min(high));
        self.rows = Some(if rows.end < high { rows.end } else { 0 });

        self.scene.time = now.ms();
        self.scene.things.clear();
        for i in rows.start * wide..rows.end * wide {
            self.keep(state, now, i, true);
        }
        let nodes: usize = near.iter().map(|window| (window.columns * window.rows) as usize).sum();
        let turns = (nodes / NEAR_NODES).clamp(NEAR, NEAR_SLOWEST);
        let turn = self.near % turns;
        self.near = turn + 1;
        for window in near {
            for y in window.y as usize..window.y as usize + window.rows as usize {
                for i in (y * wide + window.x as usize..).take(window.columns as usize) {
                    let p = size.point(i);
                    if y % turns == turn {
                        let before = self.scene.land.fog[i];
                        self.compare(state, p);
                        if !rows.contains(&y) {
                            // (what comes out of the fog is as new as what has just been built)
                            self.keep(state, now, i, before != self.scene.land.fog[i]);
                        }
                    }
                    if !state.world.figures(p).is_empty() {
                        self.moves_at(state, now, p);
                    }
                }
            }
        }
        let always = std::mem::take(&mut self.always);
        always.iter().for_each(|i| self.stands_at(state, now, size.point(*i as usize)));
        self.always = always;
        self.shots(now);
        rows
    }

    /// Looks what stands on a node, for [`Eyes::show_on`]: that is told if it is something else than before, or if it
    /// is its `turn`. What does not stand still any more, or never does, is told for every picture from then on.
    fn keep(&mut self, state: &State, now: Now, i: usize, turn: bool) {
        let p = state.world.size().point(i);
        let object = state.object_at(p);
        let (before, was) = self.stood[i];
        if !turn && object == before && (was || object.is_none()) {
            return;
        }
        let kind = object.and_then(|id| state.obj(id)).map(|o| &o.kind);
        let always = match self.knows(state, p) {
            Knows::Unseen => false,
            Knows::Remembered(memory) => !matches!(memory.object, None | Some(Seen::Tree { .. } | Seen::Granite { .. })),
            Knows::Visible => kind.is_some_and(|kind| !is_still(kind)),
        };
        self.stood[i] = (object, always);
        if always != was {
            _ = if always { self.always.insert(i as u32) } else { self.always.remove(&(i as u32)) };
        }
        if !always && (turn || object != before) {
            self.stands_at(state, now, p);
        }
    }

    /// Whoever kept in mind what stands there has not looked for a while: the next [`Eyes::show_on`] tells everything.
    pub fn forget(&mut self) {
        self.rows = None;
    }

    fn shots(&mut self, now: Now) {
        self.scene.shots.clear();
        for (from, stone) in &self.stones {
            let at = |p: Pt| (p.x, p.y);
            let shot = coming::stone(at(*from), at(stone.node), stone.bursting, now.timer(stone.timer));
            self.scene.shots.push(shot);
        }
    }

    /// The whole map with its trees, stones and houses, for the small map.
    pub fn whole_map(&self, state: &State) -> Scene {
        let mut things = Vec::new();
        let mut add = |p: Pt, what| things.push(Thing { x: p.x, y: p.y, player: 0, number: 0, what });
        for p in state.world.size().points() {
            let seen = match self.knows(state, p) {
                Knows::Unseen => None,
                Knows::Remembered(memory) => memory.object,
                Knows::Visible => {
                    let object = state.object_at(p).and_then(|id| state.obj(id));
                    match object.map(|o| &o.kind) {
                        Some(Kind::Tree(t)) => Some(Seen::Tree { kind: t.kind, size: t.size }),
                        Some(Kind::Granite(g)) => Some(Seen::Granite { kind: g.kind, size: g.size }),
                        Some(Kind::Building(b)) => {
                            Some(Seen::Building { typ: b.typ, nation: b.nation })
                        }
                        _ => None,
                    }
                }
            };
            match seen {
                Some(Seen::Tree { kind, size }) => add(p, What::Nature(tree(kind, size), None)),
                Some(Seen::Granite { kind, size }) => {
                    add(p, What::Nature(NatureInfo::Granite { kind, size }, None))
                }
                Some(Seen::Building { typ, nation }) => {
                    let info = house(typ, nation);
                    add(p, What::Building(info))
                }
                Some(Seen::Site { .. } | Seen::Flag { .. }) | None => {}
            }
        }
        let (land, players) = (self.scene.land.clone(), self.scene.players.clone());
        Scene { things, ..Scene::new(land, players) }
    }

    fn stands_at(&mut self, state: &State, now: Now, p: Pt) {
        match self.knows(state, p) {
            Knows::Unseen => {}
            Knows::Remembered(memory) => {
                let others = |seen: &Seen| match seen {
                    Seen::Tree { .. } | Seen::Granite { .. } => true,
                    Seen::Flag { player, .. } => state.is_guest(*player),
                    _ => memory.owner != 0 && state.is_guest(memory.owner - 1),
                };
                if let Some(seen) = memory.object.filter(|s| self.among.is_none() || !others(s)) {
                    self.remembered(state, p, memory.owner, seen);
                }
            }
            Knows::Visible => {
                if let Some(id) = state.object_at(p)
                    && let Some(object) = state.obj(id)
                    && !self.drawn_by_other(state, &object.kind)
                {
                    self.object(state, now, p, id, &object.kind);
                }
            }
        }
    }

    fn moves_at(&mut self, state: &State, now: Now, p: Pt) {
        if *self.knows(state, p) != Knows::Visible {
            return;
        }
        for &id in state.world.figures(p) {
            let Some(object) = state.obj(id) else { continue };
            if let (Kind::Fight(fight), Some(look)) = (&object.kind, state.fight_look(id)) {
                let one = |i: usize| look.fighters[i].map(|f| fighter(state, fight.fighters[i].map_or(0, number), f));
                let two = coming::fight([one(0), one(1)], now.progress(look.since, look.length));
                self.scene.things.extend(two.map(|(player, number, what)| Thing { x: p.x, y: p.y, player, number, what }));
            }
            if let Some((player, what)) = moving(state, now, id, &object.kind) {
                self.scene.things.push(Thing { x: p.x, y: p.y, player, number: number(id), what });
            }
        }
    }

    fn way_to_flag(&self, p: Pt) -> [f32; 2] {
        self.scene.land.way(p.x as i32, p.y as i32, Direction::SouthEast)
    }

    fn object(&mut self, state: &State, now: Now, p: Pt, id: ObjId, kind: &Kind) {
        let flag = if matches!(kind, Kind::Building(_) | Kind::Site(_)) { self.way_to_flag(p) } else { [0.0; 2] };
        if let Some((player, what)) = standing(state, now, id, kind, flag) {
            self.scene.things.push(Thing { x: p.x, y: p.y, player, number: 0, what });
        }
    }

    fn remembered(&mut self, state: &State, p: Pt, owner: u8, seen: Seen) {
        let what = match seen {
            Seen::Building { typ, nation } => {
                let mut info = house(typ, nation);
                info.flag = self.way_to_flag(p);
                What::Building(info)
            }
            Seen::Site { typ, nation, built } => {
                let mut info = house(typ, nation);
                info.flag = self.way_to_flag(p);
                info.stage = match built {
                    Some(steps) => construction(state.numbers().house(typ), steps, 0, 0),
                    None => Stage::Levelling,
                };
                What::Building(info)
            }
            Seen::Flag { player, look, .. } => {
                let what = What::Flag { kind: flag_kind(look), goods: [None; 8] };
                self.scene.things.push(Thing { x: p.x, y: p.y, player, number: 0, what });
                return;
            }
            Seen::Tree { kind, size } => What::Nature(tree(kind, size), None),
            Seen::Granite { kind, size } => What::Nature(NatureInfo::Granite { kind, size }, None),
        };
        let player = owner.saturating_sub(1);
        self.scene.things.push(Thing { x: p.x, y: p.y, player, number: 0, what });
    }
}

/// Settlers I has a post halfway between two nodes when only one of them belongs to a player
/// or both to different ones.
fn posts(state: &State, p: Pt) -> [u8; 4] {
    let own = state.world.owner(p);
    let size = state.world.size();
    let post = |dir| {
        let other = state.world.owner(size.neighbour(p, dir));
        if own == other { 0 } else if own != 0 { own } else { other }
    };
    [0, post(Dir::E), post(Dir::SE), post(Dir::SW)]
}

/// The nodes of a window, each once: a view may be wider than the map.
pub fn nodes(land: &Land, window: &Window) -> impl Iterator<Item = Pt> + use<> {
    let (columns, rows) = (window.columns.min(land.width as u32), window.rows.min(land.height as u32));
    let mut map = Land::new(land.landscape, 0, 0, 0);
    (map.width, map.height, map.shift) = (land.width, land.height, land.shift);
    let (x0, y0, width) = (window.x, window.y, u32::from(land.width));
    (0..rows).flat_map(move |row| {
        let (x, y) = map.wrap(x0, y0 + row as i32);
        let first = u32::from(x);
        (first..first + columns).map(move |x| Pt { x: if x < width { x } else { x - width } as u16, y })
    })
}

/// The middle of the land the camera shows, kept on the map.
pub fn wrap_camera(land: &Land, camera: &mut Camera) {
    camera.center = land.keep(camera.center);
}

pub fn road(look: RoadLook) -> Option<RoadKind> {
    match look {
        RoadLook::None => None,
        RoadLook::Normal => Some(RoadKind::Normal),
        RoadLook::Donkey => Some(RoadKind::Upgraded),
        RoadLook::Boat => Some(RoadKind::Boat),
    }
}

fn flag_kind(look: FlagLook) -> FlagKind {
    match look {
        FlagLook::Normal => FlagKind::Normal,
        FlagLook::Large => FlagKind::Large,
        FlagLook::Water => FlagKind::Water,
    }
}

fn tree(kind: u8, size: u8) -> NatureInfo {
    let phase = if size >= 3 { TreePhase::Grown } else { TreePhase::Young { size, growing: None } };
    NatureInfo::Tree { kind, phase }
}

/// How high the scaffolding and the walls are after so many strokes. The boards
/// make the first, the stones the second; without stones it is half and half.
fn construction(costs: &wusel_s2::numbers::House, strokes: u8, boards: u8, stones: u8) -> Stage {
    let per_ware = wusel_s2::figures::builder::STEPS_PER_WARE as u32;
    let (first, second) = match costs.stones as u32 {
        0 => (costs.boards as u32 * per_ware / 2, costs.boards as u32 * per_ware / 2),
        stones => (costs.boards as u32 * per_ware, stones * per_ware),
    };
    let strokes = strokes as u32;
    let percent = |done: u32, of: u32| (done.min(of) * 100 / of.max(1)) as u8;
    Stage::Construction {
        boards,
        stones,
        frame: percent(strokes, first),
        walls: percent(strokes.saturating_sub(first), second),
    }
}

/// A building of the rules as the view knows it.
fn house(typ: data::BuildingType, nation: data::Nation) -> BuildingInfo {
    let info = BuildingInfo::new(names::building_shown(typ), names::nation(nation));
    BuildingInfo { own: names::building_own(typ), ..info }
}

fn site(state: &State, site: &Site, flag: [f32; 2]) -> BuildingInfo {
    let nation = state.players[site.node.player as usize].nation;
    let mut info = house(site.typ, nation);
    info.flag = flag;
    info.stage = match site.planing {
        true => Stage::Levelling,
        false => construction(state.numbers().house(site.typ), site.progress, site.boards, site.stones),
    };
    info
}

/// Milliseconds of one round of a work whose length is not known.
const WORK_ROUND: u32 = 13_600;

fn building(state: &State, now: Now, id: ObjId, b: &Building, flag: [f32; 2]) -> BuildingInfo {
    let look = state.building_look(id);
    let mut info = house(b.typ, b.nation);
    info.flag = flag;
    let mission = state.mission.as_ref().and_then(|progress| progress.id.mission());
    if b.typ == BuildingType::Headquarters && b.node.player == HUMAN && mission.is_some_and(|m| m.tent) {
        info.stage = Stage::Tent;
    }
    if let Some(look) = look {
        info.door_open = look.door_open;
        info.staffed = look.staffed;
        info.stopped = look.stopped;
        info.productivity = look.productivity.unwrap_or(0).min(100) as u8;
        // Mills and mines also run while somebody is on his way out.
        info.work = look.work.map(|work| now.progress(work.since, work.length));
        if info.work.is_none() && look.working {
            info.work = Some(Progress::new(now.ms() % WORK_ROUND, WORK_ROUND));
        }
        info.soldiers = look.soldiers as u8;
        info.one_flag = state.is_first(b.node.player);
        info.border = look.border.map(|border| match border {
            Border::Far => BorderDistance::Far,
            Border::Mid => BorderDistance::Middle,
            Border::Harbor => BorderDistance::Harbor,
            Border::Near => BorderDistance::Near,
        });
        let swing = look.work.map_or(Progress::new(0, 1), |w| now.progress(w.since, w.length));
        info.catapult = coming::catapult(look.shooting.map(|s| (s.steps, s.done)), swing);
        info.expedition = look.expedition.map(|e| Expedition {
            boards: e.boards.min(255) as u8,
            stones: e.stones.min(255) as u8,
            builder: e.builder,
        });
    }
    info
}

/// For [`Thing::number`].
fn number(id: ObjId) -> u32 {
    id.number.wrapping_add(1)
}

fn fighter(state: &State, number: u32, f: wusel_s2::appearance::Fighter) -> Fighter {
    Fighter {
        player: f.player,
        number,
        nation: names::nation(state.players[f.player as usize].nation),
        job: names::job_shown(f.job),
        act: match f.act {
            FightAct::StepApart => Fight::StepApart,
            FightAct::Attack => Fight::Attack,
            FightAct::Parry(way) => Fight::Parry(way),
            FightAct::Hit { by } => Fight::Hit { by },
            FightAct::Die => Fight::Die,
        },
        armored: f.armored,
    }
}

fn flag(state: &State, flag: &Flag) -> What {
    let mut goods = [None; 8];
    for (to, &ware) in goods.iter_mut().zip(&flag.wares) {
        if let Some(Kind::Ware(ware)) = state.obj(ware).map(|o| &o.kind) {
            *to = Some(names::good(ware.good));
        }
    }
    What::Flag { kind: flag_kind(flag.look), goods }
}

/// Does it stand or lie there like that for seconds, or grow so slowly that nobody sees it?
fn is_still(kind: &Kind) -> bool {
    match kind {
        Kind::Tree(tree) => !matches!(tree.state, TreeState::Falling | TreeState::Fallen),
        Kind::Granite(_) | Kind::Field(_) | Kind::Decoration(_) | Kind::Fading(_) | Kind::Sign(..) | Kind::Skeleton(_) | Kind::Extension(_) => true,
        _ => false,
    }
}

/// What stands on a node, and whose it is. Nothing for what is not to be seen:
/// the wings of a castle.
pub fn standing(
    state: &State,
    now: Now,
    id: ObjId,
    kind: &Kind,
    to_flag: [f32; 2],
) -> Option<(u8, What)> {
    let nature = |info| Some((0, What::Nature(info, None)));
    match kind {
        Kind::Tree(t) => nature(NatureInfo::Tree {
            kind: t.kind,
            phase: match t.state {
                TreeState::Falling => TreePhase::Falling(now.timer(t.timer)),
                TreeState::Fallen => TreePhase::Lying,
                TreeState::Growing => {
                    TreePhase::Young { size: t.size, growing: Some(now.timer(t.timer)) }
                }
                TreeState::Waiting => TreePhase::Young { size: t.size, growing: None },
                TreeState::Sapling => TreePhase::Young { size: 0, growing: None },
                TreeState::Grown | TreeState::AboutToFall => return nature(tree(t.kind, t.size)),
            },
        }),
        Kind::Granite(g) => nature(NatureInfo::Granite { kind: g.kind, size: g.size }),
        Kind::Field(f) => {
            let (kind, size, vines) = (f.kind, f.size, f.crop == Crop::Grapes);
            let growing = match f.state {
                FieldState::Growing => Some(now.timer(f.timer)),
                // (corn of the first game grows from one round to the next)
                _ => f.is_between().then(|| Progress::new(3, 4)),
            };
            nature(match (f.state == FieldState::Withering).then(|| now.timer(f.timer)) {
                Some(progress) if vines => NatureInfo::VineWithering { kind, size, progress },
                Some(progress) => NatureInfo::GrainWithering { kind, size, progress },
                None if vines => NatureInfo::Vine { kind, size, growing },
                None => NatureInfo::Grain { kind, size, growing },
            })
        }
        Kind::Decoration(d) => {
            let index = d.picture.index as usize;
            nature(NatureInfo::Decoration(match d.picture.archive {
                0 => MapPicture::Map(index),
                wusel_s2::first_land::FIRST_PICTURES => MapPicture::First(index),
                n => MapPicture::Mission { file: n as usize - 1, index },
            }))
        }
        Kind::Fading(f) => nature(match f.trace {
            Trace::CutCorn => {
                let kind = id_number(id) as usize % 2;
                NatureInfo::Decoration(MapPicture::Map(CUT_FIELD + kind * 5))
            }
            Trace::CutGrapes => NatureInfo::CutVine { kind: id_number(id) as u8 % 2 },
            Trace::Ashes => NatureInfo::Ashes,
            Trace::Stump | Trace::Sign => NatureInfo::Decoration(MapPicture::Map(STUMP)),
        }),
        Kind::Pile(p) => nature(NatureInfo::Pile(match p.state {
            PileState::Wood => {
                let built = (p.sub_step.min(BUILDING_STEPS) as u32 * 100 / BUILDING_STEPS as u32) as u8;
                if p.step == 0 { PileInfo::Wood(built) } else { PileInfo::Cover(built) }
            }
            PileState::Smoldering => PileInfo::Smouldering,
            PileState::RemoveCover => PileInfo::Uncovering(p.step),
            PileState::Harvest => PileInfo::Harvest(p.step),
        })),
        Kind::Sign(fading, resource) => nature(NatureInfo::Sign {
            // The view knows the amounts of the map, 0 to 7.
            found: names::resource(resource.kind).map(|kind| (kind, resource.amount.min(7))),
            fading: fading.fading.then(|| now.timer(fading.timer)),
        }),
        Kind::Skeleton(s) => nature(NatureInfo::Skeleton { kind: s.old as u8 }),
        Kind::Fire(f) => {
            Some((0, What::Fire(FireInfo { large: f.big, progress: now.timer(f.timer) })))
        }
        Kind::Flag(f) => Some((f.node.player, flag(state, f))),
        Kind::Site(s) => Some((s.node.player, What::Building(site(state, s, to_flag)))),
        Kind::Building(b) => {
            Some((b.node.player, What::Building(building(state, now, id, b, to_flag))))
        }
        Kind::ShipSite(s) => Some((s.player, What::ShipSite(s.percent(state.numbers())))),
        Kind::Extension(_)
        | Kind::Figure(_)
        | Kind::Animal(_)
        | Kind::Ship(_)
        // Two people: [`Eyes::show`] adds them.
        | Kind::Fight(_)
        | Kind::Stone(_)
        | Kind::BurnedWarehouse(_)
        | Kind::Road(_)
        | Kind::Ware(_) => None,
    }
}

/// People and animals on a node or on the way from it to the next. Nothing for
/// those who are in a building.
pub fn moving(state: &State, now: Now, id: ObjId, kind: &Kind) -> Option<(u8, What)> {
    match kind {
        Kind::Figure(f) => {
            person(state, now, id, f).map(|(info, way)| (f.player, What::Settler(info, way)))
        }
        Kind::Animal(a) => {
            let (info, way) = animal(now, a);
            Some((0, What::Nature(info, way)))
        }
        Kind::Ship(s) => {
            let look = state.ship_look(id)?;
            let info = ShipInfo {
                nation: names::nation(state.players[look.player as usize].nation),
                direction: names::direction(look.dir),
                sailing: look.sailing,
                loaded: look.loaded,
                expedition: look.expedition,
            };
            Some((look.player, coming::ship(info, step(now, &s.walk))))
        }
        _ => None,
    }
}

/// How far a step has got; `None`: stands on its node.
fn step(now: Now, walk: &Walk) -> Option<f32> {
    if walk.moving {
        return Some(now.timer(walk.timer).fraction());
    }
    walk.paused.map(|(done, length)| (done as f32 / length.max(1) as f32).min(1.0))
}

/// Where somebody is on the land, in its pixels. Nothing: they are gone or in a
/// building.
pub fn whereabouts(state: &State, land: &Land, now: Now, id: ObjId) -> Option<[f32; 2]> {
    let look = state.figure_look(id).filter(|l| !l.inside)?;
    let object = state.obj(id)?;
    let Kind::Figure(f) = &object.kind else { return None };
    let (x, y) = (object.pos.x as i32, object.pos.y as i32);
    let at = land.place(x, y);
    let way = land.way(x, y, names::direction(look.dir));
    let done = step(now, &f.walk).unwrap_or(0.0);
    Some([0, 1].map(|i| at[i] + way[i] * done))
}

/// Any number that stays the same as long as the thing exists.
pub fn id_number(id: ObjId) -> u32 {
    id.number.wrapping_mul(0x9e37_79b1).rotate_left(9)
}

/// Which way a builder hammers: at the left or right wall, or kneeling.
pub fn side(builder: &wusel_s2::figures::builder::Builder) -> i8 {
    match builder.offset.0 {
        ..-5 => -1,
        6.. => 1,
        _ => 0,
    }
}

fn person(state: &State, now: Now, id: ObjId, f: &Figure) -> Option<(SettlerInfo, Option<Way>)> {
    use wusel_s2::data::Job;
    let look = state.figure_look(id)?;
    // Builders work on the node of their site, everybody else at home is inside.
    if look.inside {
        return None;
    }
    let person = match look.job {
        // He walks in front of a caravan.
        Job::Helper if look.leads => Person::Worker(names::job_shown(Job::Scout)),
        Job::Helper => Person::Carrier {
            fat: match &f.role {
                Role::Carrier(c) => c.fat,
                Role::WarehouseWorker(w) => w.fat,
                _ => false,
            },
        },
        Job::PackDonkey => Person::Donkey,
        Job::BoatCarrier => Person::Boat,
        job => Person::Worker(names::job_shown(job)),
    };
    let nation = state.players[f.player as usize].nation;
    let mut info = SettlerInfo {
        person,
        nation: names::nation(nation),
        carrying: look.carries.map(names::good),
        direction: names::direction(look.dir),
        pose: Pose::Stand,
        armored: look.armored,
        clothes: None,
        load: None,
    };
    if let Some(t) = step(now, &f.walk) {
        if f.walk.moving {
            info.pose = Pose::Walk { cycle: 0.0 };
        }
        return Some((info, Some(Way::ToNext(t))));
    }
    if let (Role::Builder(b), Phase::Job) = (&f.role, f.phase) {
        let progress = now.timer(f.walk.timer);
        let at = |(x, y): (i16, i16)| [x as f32, y as f32];
        let (from, to) = (at(b.offset), at(b.next_offset));
        match b.state {
            BuilderState::Waiting | BuilderState::Walking => {
                let t = progress.fraction();
                // Twelve steps of eight that make a cycle.
                info.pose = Pose::Walk { cycle: t * 1.5 };
                let place = [0, 1].map(|i| from[i] + (to[i] - from[i]) * t);
                return Some((info, Some(Way::FromDoor(place))));
            }
            BuilderState::Hammering => {
                info.pose = Pose::Work(Work::Build { side: side(b) }, progress);
                return Some((info, Some(Way::FromDoor(from))));
            }
            BuilderState::OnTheWay => {}
        }
    }
    if let Some(doing) = look.doing {
        let progress = now.progress(doing.since, doing.length);
        if doing.act == Act::Craft {
            return None;
        }
        if let Some(work) = doing::work(doing.act, 0) {
            info.pose = Pose::Work(work, progress);
        }
        return Some((info, None));
    }
    if let Role::Carrier(c) = &f.role
        && c.state == CarrierState::WaitForWare
        && f.phase == Phase::Job
        && let Person::Carrier { fat } = person
        && let Some(idle) = idle(now, c.idle_since, id_number(id), fat)
    {
        info.pose = idle;
    }
    Some((info, None))
}

/// Pictures in the small animations of thin and fat carriers, 150 ms each.
const IDLE: [&[u32]; 2] = [&[11, 10, 35, 10, 20], &[9, 12, 12, 13]];
const IDLE_PICTURE: u32 = 150;
/// Frames until the next one: these, and up to as many more.
const IDLE_WAIT: u32 = 200;

/// A carrier who waits for work yawns, reads the paper and so on every now and
/// then. The original draws lots for it; here it follows from the time and who
/// he is, so nothing has to be kept.
fn idle(now: Now, since: u32, who: u32, fat: bool) -> Option<Pose> {
    let kinds = IDLE[fat as usize];
    let waited = now.frame.saturating_sub(since);
    // Each round: a pause, then one animation, both chosen by its number.
    let longest = 35 * IDLE_PICTURE / doing::FRAME;
    let round = 2 * IDLE_WAIT + longest;
    let number = waited / round;
    let mix = (who ^ number.wrapping_mul(0x9e37_79b1)).wrapping_mul(0x85eb_ca6b).rotate_left(15);
    let start = IDLE_WAIT + mix % IDLE_WAIT;
    let kind = (mix >> 16) % kinds.len() as u32;
    let length = kinds[kind as usize] * IDLE_PICTURE;
    let within = (waited % round).checked_sub(start)? * doing::FRAME
        + (now.part * doing::FRAME as f32) as u32;
    (within < length).then(|| Pose::Idle { number: kind, progress: Progress::new(within, length) })
}

fn animal(now: Now, a: &Animal) -> (NatureInfo, Option<Way>) {
    let info = |pose, fading| NatureInfo::Animal {
        species: names::species(a.species),
        direction: names::direction(a.walk.dir),
        pose,
        fading,
    };
    match a.state {
        AnimalState::Dead => (info(AnimalPose::Dead, None), None),
        AnimalState::Fading => (info(AnimalPose::Dead, Some(now.timer(a.walk.timer))), None),
        AnimalState::Walking
        | AnimalState::Resting
        | AnimalState::LastSteps
        | AnimalState::WaitingForHunter => match step(now, &a.walk) {
            Some(t) => (info(AnimalPose::Walk { cycle: 0.0 }, None), Some(Way::ToNext(t))),
            None => (info(AnimalPose::Stand, None), None),
        },
    }
}
