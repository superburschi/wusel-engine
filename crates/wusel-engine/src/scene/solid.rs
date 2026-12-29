// SPDX-License-Identifier: GPL-3.0-or-later

//! The same match in 3D: instead of the ground and what stands on it one of [`wusel_view_3d`]. The interface,
//! windows and orders stay those of the scene, and its flat camera stays the truth about where the player
//! looks: whatever moves that (a click on the small map, a jump to a message) moves this one along.
//!
//! Nothing of it is there before the player wants it. Then a thread gets everything ready, and the flat picture
//! stays until it is.

use super::{Scene, disguise, pastime, pile_patch, vehicle_progress, work, worker_patch};
use crate::gpu::Gpu;
use crate::mil_view::{self, fx};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Instant;
use wgpu::ErrorFilter;
use wusel_game::dark::{MANAKOPTER, set::look};
use wusel_game::entity::{Activity, Building, Entity, Kind, RoleState};
use wusel_game::game::{Game, TICKS_PER_SECOND};
use wusel_game::grid::Pos;
use wusel_game::military::missile;
use wusel_game::vehicle::{TURN_SUB, vt};
use wusel_game::world::{Edge, World, flag};
use wusel_gpu::Camera;
use wusel_gpu3d::{Pace, Renderer, View};
use wusel_threads::pieces::Pieces;
use wusel_view_3d::fourth::{Animal, Built, Changed, Craft, Effect, Fields, Fourth, House, Missile, Person, Pile, Shot, Told, Vehicle};
use wusel_view_3d::pick::{Sight, Spot};
use wusel_view_3d::pose::Pose;
use wusel_view_3d::terms::Puff;
use wusel_view_3d::view::Played;

/// Milliseconds the card may take for a picture, as in the other games.
const GOAL: f32 = 13.5;
/// The picture of a house that has none: its upper left corner and its size.
const HOUSE: ([i16; 2], [i16; 2]) = ([-60, -100], [120, 130]);
/// From this step of the fog on nobody and nothing that moves is to be seen.
const FOG: u8 = 3;

/// The land at one moment. A copy costs next to nothing.
#[derive(Clone)]
struct Land {
    size: (u16, u16, Option<i32>),
    height: Pieces<u8>,
    ground: Pieces<u8>,
    flags: Pieces<u8>,
    deco: Pieces<u16>,
    stage: Pieces<u8>,
    border: Pieces<bool>,
    owner: Pieces<u8>,
    /// Empty: everything is seen.
    fog: Vec<u8>,
}

impl Land {
    fn of(g: &Game, fog: Option<&wusel_game::fog::Fog>) -> Land {
        let w = &g.world;
        let round = match w.edge {
            Edge::Wrap { shift } => Some(shift),
            _ => None,
        };
        Land {
            size: (w.w as u16, w.h as u16, round),
            height: w.height.clone(),
            ground: w.ground.clone(),
            flags: w.flags.clone(),
            deco: w.deco.clone(),
            stage: w.deco_stage.clone(),
            border: g.mil.border.clone(),
            owner: w.owner.clone(),
            fog: fog.map(|f| f.shown.clone()).unwrap_or_default(),
        }
    }

    /// Which nodes are different there.
    fn changed(&self, new: &Land) -> Changed {
        let mut changed = Changed::default();
        changed.heights.extend(self.height.differences(&new.height).map(|d| d.0 as u32));
        changed.grounds.extend(self.ground.differences(&new.ground).map(|d| d.0 as u32));
        let dark = |f: &u8| f & flag::DARK;
        changed.grounds.extend(self.flags.differences(&new.flags).filter(|(_, a, b)| dark(a) != dark(b)).map(|d| d.0 as u32));
        changed.objects.extend(self.deco.differences(&new.deco).map(|d| d.0 as u32));
        changed.objects.extend(self.stage.differences(&new.stage).map(|d| d.0 as u32));
        changed.borders.extend(self.border.differences(&new.border).map(|d| d.0 as u32));
        changed.borders.extend(self.owner.differences(&new.owner).filter(|(i, ..)| new.border[*i]).map(|d| d.0 as u32));
        if self.fog != new.fog {
            for i in 0..self.height.len() {
                let (was, now) = (self.fog(i), new.fog(i));
                if was != now {
                    changed.fog.push(i as u32);
                    if (was < FOG) != (now < FOG) && new.border[i] {
                        changed.borders.push(i as u32);
                    }
                }
            }
        }
        changed
    }
}

impl Fields for Land {
    fn height(&self, node: usize) -> u8 {
        self.height[node]
    }

    fn ground(&self, node: usize) -> (u8, bool) {
        (self.ground[node], self.flags[node] & flag::DARK != 0)
    }

    fn object(&self, node: usize) -> (u16, u8) {
        (self.deco[node], self.stage[node])
    }

    fn fog(&self, node: usize) -> u8 {
        self.fog.get(node).copied().unwrap_or(0)
    }

    fn border(&self, node: usize) -> u8 {
        if self.border[node] && Fields::fog(self, node) < FOG { self.owner[node] } else { 0 }
    }
}

type Made = anyhow::Result<Played<Fourth>>;

/// The picture in 3D of one scene.
#[derive(Default)]
pub(super) struct Solid {
    coming: Option<Receiver<Made>>,
    /// It cannot be, and why.
    failed: Option<String>,
    played: Option<Played<Fourth>>,
    pose: Option<Pose>,
    view: Option<View>,
    /// The land as the picture has it by now.
    land: Option<Land>,
    /// Upper left corners and sizes of the pictures of houses, by tribe and type.
    pictures: HashMap<(u8, u16), ([i16; 2], [i16; 2])>,
    /// The next picture is in 3D.
    pub on: bool,
    /// Pixels of the target that it fills.
    pub part: (u32, u32),
    last: Option<Instant>,
}

/// What a card refuses while something is made with it is an error of that; otherwise it would be the end of
/// the program.
fn allowed<T>(gpu: &Gpu, make: impl FnOnce() -> anyhow::Result<T>) -> anyhow::Result<T> {
    let scopes = [ErrorFilter::Internal, ErrorFilter::OutOfMemory, ErrorFilter::Validation].map(|f| gpu.device.push_error_scope(f));
    let made = make();
    // (the last one is the first to go)
    let refused: Vec<_> = scopes.into_iter().rev().filter_map(|scope| pollster::block_on(scope.pop())).collect();
    refused.into_iter().next().map_or(made, |error| Err(anyhow::anyhow!("the card refuses it: {error}")))
}

impl Solid {
    /// What is where on the picture, whose size is told in pixels of the interface. `None`: it is flat.
    pub fn sight(&self, size: (u32, u32)) -> Option<Sight<'_, Fourth>> {
        let (played, view) = self.played.as_ref().zip(self.view.as_ref()).filter(|_| self.on)?;
        Some(played.sight(view, size))
    }

    /// Is whoever looks on their feet?
    pub fn walks(&self) -> bool {
        self.pose.as_ref().is_some_and(Pose::walks)
    }

    /// It is wanted, and will be there soon.
    pub fn comes(&self) -> bool {
        self.coming.is_some()
    }

    pub fn paint(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(played) = &self.played {
            played.show.paint(pass);
        }
    }

    /// Does something with the camera, which may move what it looks at. `to` gets where the flat one looks now.
    fn pose<T>(&mut self, camera: Camera, size: (u32, u32), keep: &dyn Fn([f32; 2]) -> [f32; 2], act: impl FnOnce(&mut Pose, &wusel_view_3d::pose::Site) -> T) -> Option<T> {
        let played = self.played.as_ref()?;
        let walls = |at| played.walls(at);
        let site = played.site(camera, size, keep, &walls);
        let pose = self.pose.get_or_insert_with(|| Pose::new(&site.flat));
        Some(act(pose, &site))
    }
}

/// The place closest to the middle of the picture, if something is seen more than once.
pub(super) fn first(spots: impl Iterator<Item = Spot>, size: (u32, u32)) -> Option<Spot> {
    let off = |s: &Spot| (s.at[0] - size.0 as f32 / 2.0).hypot(s.at[1] - size.1 as f32 / 2.0);
    spots.filter(|s| s.ahead > 0.0).min_by(|a, b| off(a).total_cmp(&off(b)))
}

impl Scene {
    /// Is the land seen in 3D now?
    pub fn in_3d(&self) -> bool {
        self.solid.on
    }

    /// Before every picture: gets it ready if the player wants it. `wait` until everything is there.
    pub(super) fn go_solid(&mut self, gpu: &Gpu, format: wgpu::TextureFormat) {
        let may = self.guests.is_none() && !self.bare && !self.blind;
        self.solid.on = false;
        if !may || !crate::options::wants_solid() || !crate::options::on("view_3d") {
            // (switched on again, it is tried again)
            self.solid.failed = None;
            return;
        }
        if self.solid.played.is_none() && self.solid.failed.is_none() {
            if self.solid.coming.is_none() {
                self.begin_solid(gpu, format);
            }
            let made = self.solid.coming.as_ref().and_then(|coming| match coming.try_recv() {
                Err(TryRecvError::Empty) if crate::solid::waits() => coming.recv().ok(),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(Err(anyhow::anyhow!("the thread has stopped"))),
                Ok(made) => Some(made),
            });
            if let Some(made) = made {
                self.solid.coming = None;
                match made {
                    Ok(played) => self.solid.played = Some(played),
                    Err(error) => {
                        log::warn!("no picture in 3D: {error:#}");
                        self.solid.failed = Some(format!("{error:#}"));
                    }
                }
            }
        }
        self.solid.on = self.solid.played.is_some();
    }

    /// Colour and tribe of everybody.
    fn sides(&self) -> Vec<([u8; 3], u8)> {
        let g = self.session.game();
        (1..=g.players.len()).map(|p| (self.sprites.worn.rgb(p as u8 - 1), g.tribe_of(p as u8))).collect()
    }

    fn begin_solid(&mut self, gpu: &Gpu, format: wgpu::TextureFormat) {
        let land = Land::of(self.session.game(), self.mil.fog.as_ref());
        self.solid.land = Some(land.clone());
        let (gpu, wait, players) = (gpu.clone(), crate::solid::waits(), self.sides());
        let (send, coming) = channel();
        let make = move || {
            let new = || {
                let mut renderer = Renderer::new(&gpu, format);
                // (whoever waits takes single pictures, and they shall always be the same)
                if !wait {
                    renderer.pace = Pace::new(&gpu, GOAL);
                }
                let told = Told {
                    time: 0.0,
                    size: land.size,
                    fields: &land,
                    changed: Changed::default(),
                    players: &players,
                    houses: Vec::new(),
                    people: Vec::new(),
                    piles: Vec::new(),
                    vehicles: Vec::new(),
                    animals: Vec::new(),
                    shots: Vec::new(),
                    effects: Vec::new(),
                    about: ([0.0; 2], 0.0),
                };
                let choice = wusel_view_3d::fourth::Choice { apart: true, ..Default::default() };
                Played::fourth(&gpu, renderer, &*crate::solid::sources()?, &told, &choice)
            };
            _ = send.send(allowed(&gpu, new));
        };
        match std::thread::Builder::new().name("3d".into()).spawn(make) {
            Ok(_) => self.solid.coming = Some(coming),
            Err(error) => self.solid.failed = Some(error.to_string()),
        }
    }

    /// Does something with the camera of the picture in 3D.
    pub(crate) fn with_pose<T>(&mut self, act: impl FnOnce(&mut Pose, &wusel_view_3d::pose::Site) -> T) -> Option<T> {
        let (w, h) = self.view;
        let w4 = &self.session.game().world;
        let (wide, high) = (w4.w as f32, w4.h as f32);
        // (the middle of the picture stays on the map)
        let keep = move |[x, y]: [f32; 2]| {
            let y = y.clamp(0.0, high * crate::landscape::TILE_H);
            let left = -y / crate::landscape::TILE_H * 0.5 * crate::landscape::TILE_W;
            [x.clamp(left, left + wide * crate::landscape::TILE_W), y]
        };
        if !self.solid.on {
            return None;
        }
        self.solid.pose(self.camera, (w, h), &keep, act)
    }

    /// The camera goes where it has to.
    fn advance_pose(&mut self) -> Option<View> {
        let now = Instant::now();
        let last = self.solid.last.replace(now);
        let dt = if crate::solid::waits() { 0.0 } else { last.map_or(0.0, |l| (now - l).as_secs_f32().min(0.1)) };
        let (center, view) = self.with_pose(|pose, site| {
            pose.tick(dt);
            pose.settle(site, dt);
            (pose.follow(site), pose.view(site))
        })?;
        self.camera.center = center;
        Some(view)
    }

    /// Everything of the picture in 3D that needs no render pass.
    pub(super) fn prepare_solid(&mut self, gpu: &Gpu) {
        let Some(view) = self.advance_pose() else { return self.solid.on = false };
        self.solid.view = Some(view);
        let about = Played::<Fourth>::about(&view);
        self.tell_solid(gpu, about);
        let part = self.solid.part;
        if let Some(played) = &mut self.solid.played {
            played.prepare(gpu, part, &view);
        }
    }

    fn tell_solid(&mut self, gpu: &Gpu, about: ([f32; 2], f32)) {
        let players = self.sides();
        let viewer = self.viewer();
        let tick_f = self.tick_f();
        let planned = self.planned();
        self.measure(gpu, self.preview().map(|p| p.btype));
        let planned = planned.map(|p| House { picture: self.solid.pictures.get(&(p.tribe, p.kind)).copied().unwrap_or(HOUSE), ..p });
        let g = self.session.game();
        self.damage.tidy(g);
        let new = Land::of(g, self.mil.fog.as_ref());
        let changed = self.solid.land.as_ref().map(|old| old.changed(&new)).unwrap_or_default();
        let around = Around::new(&g.world, about, tick_f);
        let mut told = Told {
            time: tick_f / TICKS_PER_SECOND as f32,
            size: new.size,
            fields: &new,
            changed,
            players: &players,
            houses: Vec::new(),
            people: Vec::new(),
            piles: Vec::new(),
            vehicles: Vec::new(),
            animals: Vec::new(),
            shots: Vec::new(),
            effects: Vec::new(),
            about,
        };
        if let Some(planned) = &planned {
            told.houses.push(*planned);
        }
        for e in g.entities.iter().filter(|e| e.alive && g.world.inside(e.pos)) {
            let fog = if e.owner == self.player { 0 } else { self.mil.fog_at(e.pos) };
            match &e.kind {
                Kind::Building(b) => {
                    if fog >= 6 {
                        continue;
                    }
                    let kind = look(e.tribe, b.btype);
                    let picture = self.solid.pictures.get(&(kind.tribe, kind.btype)).copied().unwrap_or(HOUSE);
                    let seen = fog < FOG;
                    let hurt = if seen { self.damage.level(g, e) as u8 } else { 0 };
                    told.houses.push(house(g, e, b, tick_f, (kind.tribe, kind.btype), picture, hurt, seen));
                }
                _ if fog >= FOG && !matches!(e.kind, Kind::Pile(_)) => {}
                Kind::Pile(p) => {
                    if p.amount == 0 || fog >= 6 || !around.has(e.pos) {
                        continue;
                    }
                    let at = |e: &Entity| (e.pos.x as u16, e.pos.y as u16);
                    let aside = pile_patch(g, e.pos, p);
                    // (a house's own piles lie where its picture has them)
                    let (node, aside) = match aside.zip(g.entities.get(p.building)) {
                        Some((aside, house)) => (at(house), [aside.0 as f32, aside.1 as f32]),
                        None => (at(e), [0.0; 2]),
                    };
                    told.piles.push(Pile { node, aside, good: wusel_game::folk::good_like(p.good), amount: p.amount });
                }
                Kind::Settler(s) if s.stype == MANAKOPTER => {
                    if !around.has(e.pos) {
                        continue;
                    }
                    let landed = g.dark.kopters.get(&e.id).is_none_or(|k| k.landed);
                    told.vehicles.push(Vehicle {
                        id: number(e),
                        kind: Craft::Manakopter,
                        tribe: e.tribe,
                        owner: e.owner,
                        at: around.between(s.from, e.pos, s.step_start, s.step_ticks.into()),
                        dir: s.dir.into(),
                        walks: !landed,
                        loaded: false,
                        done: 1.0,
                        fired: None,
                        flies: !landed,
                    });
                }
                Kind::Settler(s) => {
                    if !s.visible || !around.has(e.pos) {
                        continue;
                    }
                    let role = disguise::role(g, e, s, viewer);
                    let (owner, tribe, kind, good) = role.map_or((e.owner, e.tribe, s.stype, s.carrying), |r| (r.owner, r.tribe, r.stype, r.carrying));
                    let pastime = pastime(g, e, s, tick_f as u32);
                    let (movement, since) = pastime.unwrap_or((role.map_or(s.anim, |r| r.anim), s.anim_start));
                    let step = work::Step::of(g, e.tribe, s);
                    let since = step.map_or(since, |step| step.since);
                    let walks = tick_f - (s.step_start as f32) < f32::from(s.step_ticks);
                    let idle = matches!(s.activity, Activity::Idle | Activity::GoTo { .. });
                    let does = movement > 0 && !work::walks(movement) && step.is_none_or(work::Step::works) && (pastime.is_some() || s.strike || !idle);
                    told.people.push(Person {
                        id: number(e),
                        kind: wusel_game::folk::moves_like(kind),
                        tribe: wusel_game::folk::person(tribe, kind),
                        owner,
                        at: around.between(s.from, s.vpos.unwrap_or(e.pos), s.step_start, s.step_ticks.into()),
                        aside: [0.0; 2],
                        dir: s.dir % 6,
                        movement,
                        walks,
                        works: !walks && (does || role.is_some_and(|r| r.busy)),
                        since: around.since(since),
                        good: if good == 0 { 0 } else { wusel_game::folk::good_like(good) },
                        home: worker_patch(g, e.id, s).map(|id| id as u32),
                    });
                }
                Kind::Vehicle(v) => {
                    let kind = match v.vtype {
                        vt::WARSHIP => Craft::Warship,
                        vt::FERRY => Craft::Ferry,
                        vt::TRANSPORT => Craft::Transport,
                        vt::WARMACHINE => Craft::Machine,
                        vt::CART => Craft::Cart,
                        _ => continue,
                    };
                    if v.aboard != 0 || !around.has(e.pos) {
                        continue;
                    }
                    told.vehicles.push(Vehicle {
                        id: number(e),
                        kind,
                        tribe: e.tribe,
                        owner: e.owner,
                        at: around.between(v.from, e.pos, v.step_start, v.step_ticks.into()),
                        dir: v.turn_sub_at(tick_f as u32).map_or(f32::from(v.dir % 6), turned),
                        walks: tick_f - (v.step_start as f32) < v.step_ticks as f32,
                        loaded: v.loaded(),
                        done: if v.ready() { 1.0 } else { vehicle_progress(g, e, v) },
                        fired: (v.fired > 0 && v.fired as f32 <= tick_f).then(|| around.since(v.fired)),
                        flies: false,
                    });
                }
                Kind::Deco(_) => {}
            }
        }
        for (id, a) in g.animals.iter() {
            if !g.world.inside(a.pos) || self.mil.fog_at(a.pos) >= FOG || !around.has(a.pos) {
                continue;
            }
            let age = tick_f - a.step_start as f32;
            told.animals.push(Animal {
                id: id as u64,
                kind: a.species.into(),
                at: around.between(a.from, a.pos, a.step_start, a.step_ticks.into()),
                dir: a.dir % 6,
                walks: a.step_ticks > 0 && age >= 0.0 && age < a.step_ticks as f32,
                dead: matches!(a.state, wusel_game::animals::AState::Dead { .. }),
            });
        }
        self.flying(&around, &mut told.shots);
        self.happening(&around, &mut told.effects);
        if let Some(played) = &mut self.solid.played {
            played.tell(&told);
        }
        self.solid.land = Some(new);
    }

    /// The house that is about to be placed, where it can stand.
    fn planned(&self) -> Option<House> {
        let at = self.preview().filter(super::preview::Preview::fits)?;
        let tribe = self.session.game().tribe_of(self.player);
        let kind = look(tribe, at.btype);
        let node = (at.at.x as u16, at.at.y as u16);
        // (never the number of one that stands there)
        let id = 1 << 31 | u32::from(node.1) << 15 | u32::from(node.0);
        let house = House {
            id,
            node,
            tribe: kind.tribe,
            kind: kind.btype,
            owner: self.player,
            picture: HOUSE,
            built: Built::Planned,
            work: None,
            stopped: false,
            soldiers: None,
            hurt: 0,
            seen: true,
        };
        Some(house)
    }

    /// The pictures of all houses there are say how large they have to be.
    fn measure(&mut self, gpu: &Gpu, planned: Option<u16>) {
        let g = self.session.game();
        let tribe = g.tribe_of(self.player);
        let standing = g.entities.iter().filter(|e| e.alive).filter_map(|e| match &e.kind {
            Kind::Building(b) => Some((e.tribe, b.btype)),
            _ => None,
        });
        for (tribe, btype) in standing.chain(planned.map(|b| (tribe, b))) {
            let kind = look(tribe, btype);
            self.solid.pictures.entry((kind.tribe, kind.btype)).or_insert_with(|| {
                let gfx = self.sets.get(10 + u32::from(kind.tribe));
                let of = |gfx: &wusel_formats::gfx::GfxFile| {
                    let layers = gfx.building_layers(kind.btype as usize)?;
                    let info = g.building_info(tribe, btype)?;
                    let body = super::castle::body(info.house_kind, &info.patches, layers.start);
                    let image = body.and_then(|l| gfx.layer_frames(l)).or_else(|| gfx.layer_frames(layers.start + 1))?.0;
                    let s = self.sprites.get(&gpu.device, &gpu.queue, gfx, image, 0)?;
                    Some((s.offset.map(|v| v as i16), s.size.map(|v| v as i16)))
                };
                gfx.and_then(of).unwrap_or(HOUSE)
            });
        }
    }

    fn flying(&self, around: &Around, shots: &mut Vec<Shot>) {
        let place = |p: Pos| [p.x as f32, p.y as f32];
        for m in &self.mil.missiles {
            let age = around.tick - m.start as f32;
            if age < 0.0 || age >= m.ticks as f32 || !around.has(m.to) && !around.has(m.from) {
                continue;
            }
            if self.mil.fog_at(m.from) >= FOG && self.mil.fog_at(m.to) >= FOG {
                continue;
            }
            // (Thor's hammer has nothing that flies)
            if mil_view::missile_look(m.missile).is_none() {
                continue;
            }
            let (kind, size) = match m.missile {
                missile::ARROW | missile::DART => (Missile::Arrow, 1.0),
                missile::SLIME => (Missile::Magic, 1.0),
                missile::SMALL_STONE | missile::BULLET => (Missile::Stone, 0.5),
                missile::BIG_STONE => (Missile::Stone, 1.2),
                _ => (Missile::Stone, 0.9),
            };
            let part = (age / m.ticks.saturating_sub(1).max(1) as f32).min(1.0);
            shots.push(Shot { id: whence(m.start, m.from, m.to), kind, from: place(m.from), to: place(m.to), part, size });
        }
        for &(from, to, start) in &self.mil.strikes {
            let part = (around.tick - start as f32) / mil_view::STRIKE_TICKS as f32;
            if (0.0..1.0).contains(&part) && self.mil.fog_at(to) < FOG && around.has(to) {
                shots.push(Shot { id: whence(start, from, to), kind: Missile::Magic, from: place(from), to: place(to), part, size: 1.5 });
            }
        }
    }

    fn happening(&self, around: &Around, effects: &mut Vec<Effect>) {
        for ef in &self.mil.effects {
            let age = around.tick - ef.start as f32;
            if !(0.0..60.0).contains(&age) || self.mil.fog_at(ef.at) >= FOG || !around.has(ef.at) {
                continue;
            }
            let (puff, size) = match ef.effect {
                fx::IMPACT_HOUSE | fx::CRUSHSMALL | fx::DESTROYSMALL => (Puff::Collapse, 0.6),
                fx::CRUSHBIG | fx::DESTROYBIG | fx::KOPTER_EXPLODE | fx::MUSHROOMFARM_CRASH => (Puff::Collapse, 1.0),
                fx::DARKFLAME => (Puff::Flames, 0.8),
                fx::DARKSMOKE => (Puff::Smoulder, 1.0),
                _ => (Puff::Hit, 1.0),
            };
            effects.push(Effect { id: whence(ef.start, ef.at, Pos::new(ef.effect.into(), 0)), puff, at: [ef.at.x as f32, ef.at.y as f32], high: 0.0, size });
        }
    }
}

/// An entity that is never taken for another one.
fn number(e: &Entity) -> u64 {
    (u64::from(e.uid) << 20 ^ e.id as u64) & 0xff_ffff_ffff
}

/// The same for what only begins and ends.
fn whence(start: u32, from: Pos, to: Pos) -> u64 {
    [from.x, from.y, to.x, to.y].iter().fold(u64::from(start), |n, v| n.wrapping_mul(0x100_0000_01b3) ^ *v as u64) >> 8
}

/// A step of a vehicle's turn as a direction: between two of the six.
fn turned(sub: u8) -> f32 {
    let end = |d: usize| if d < 6 { f32::from(TURN_SUB[d]) } else { 16.0 };
    let dir = (0..6).rev().find(|d| f32::from(TURN_SUB[*d]) <= f32::from(sub)).unwrap_or(0);
    dir as f32 + (f32::from(sub) - end(dir)) / (end(dir + 1) - end(dir))
}

#[allow(clippy::too_many_arguments)]
fn house(g: &Game, e: &Entity, b: &Building, tick_f: f32, (tribe, kind): (u8, u16), picture: ([i16; 2], [i16; 2]), hurt: u8, seen: bool) -> House {
    let built = match &b.site {
        None => Built::Done,
        Some(site) if site.stage < 5 => Built::Levelling,
        Some(site) => {
            let done = site.work_done as f32 / site.work_total.max(1) as f32;
            Built::Rising([(2.0 * done).min(1.0), (2.0 * done - 1.0).max(0.0)])
        }
    };
    let worker = Some(b.worker).filter(|w| *w != 0 && !matches!(b.role, RoleState::NeedWorker | RoleState::WorkerComing));
    let works = worker.and_then(|w| g.entities.get(w)).and_then(|w| {
        let Kind::Settler(s) = &w.kind else { return None };
        let Activity::Job(run) = &s.activity else { return None };
        let at_it = run.building == e.id && run.until > run.started && work::Step::of(g, w.tribe, s).is_some_and(work::Step::works);
        let seconds = |ticks: f32| ticks / TICKS_PER_SECOND as f32;
        at_it.then(|| (seconds(tick_f - run.started as f32).max(0.0), seconds((run.until - run.started) as f32)))
    });
    let soldiers = g.mil.towers.get(&e.id).map(|t| t.slots.iter().filter(|s| **s != 0).count().min(255) as u8);
    House {
        id: e.id as u32,
        node: (e.pos.x as u16, e.pos.y as u16),
        tribe,
        kind,
        owner: e.owner,
        picture,
        built,
        work: works,
        stopped: b.site.is_none() && !b.working,
        soldiers,
        hurt,
        seen,
    }
}

/// How a map goes around the world: columns, rows, and how far a row is shifted beyond the edge.
type Round = Option<[i32; 3]>;

pub(super) fn round(w: &World) -> Round {
    match w.edge {
        Edge::Wrap { shift } => Some([w.w, w.h, shift]),
        _ => None,
    }
}

/// The repetition of a place that is next to another one.
fn closest(round: Round, from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let Some([w, h, shift]) = round else { return to };
    let rounds = ((from[1] - to[1]) / h as f32).round();
    let row = to[1] + rounds * h as f32;
    let column = to[0] + rounds * shift as f32;
    // (along the row, as it is seen)
    let off = (from[0] - from[1] / 2.0) - (column - row / 2.0);
    [column + (off / w as f32).round() * w as f32, row]
}

/// How much of a step somebody has done, from 0 to 1.
pub(super) fn part(tick: f32, start: u32, ticks: u32) -> f32 {
    if ticks == 0 { 1.0 } else { ((tick - start as f32) / ticks as f32).clamp(0.0, 1.0) }
}

/// Where somebody is who has come that far from one place to the next: column and row.
pub(super) fn wayside(round: Round, from: Pos, to: Pos, part: f32) -> [f32; 2] {
    let (a, b) = ([from.x as f32, from.y as f32], [to.x as f32, to.y as f32]);
    if part >= 1.0 || from == to {
        return b;
    }
    let b = closest(round, a, b);
    [a[0] + (b[0] - a[0]) * part, a[1] + (b[1] - a[1]) * part]
}

/// What is so close to the camera that it has to be told, and at what moment.
struct Around {
    wide: f32,
    round: Round,
    middle: [f32; 2],
    far: f32,
    tick: f32,
}

impl Around {
    /// `about` is in units of the world.
    fn new(w: &World, (at, far): ([f32; 2], f32), tick: f32) -> Around {
        let field = wusel_view_3d::maps::FOURTH.field;
        let row = at[1] / (wusel_land::DEEP * field);
        // (a little more, for what is large)
        Around { wide: wusel_land::DEEP, round: round(w), middle: [at[0] / field + row / 2.0, row], far: far / field + 4.0, tick }
    }

    fn has(&self, p: Pos) -> bool {
        let [c, r] = self.closest([self.middle[0], self.middle[1]], [p.x as f32, p.y as f32]);
        let (dc, dr) = (c - self.middle[0], r - self.middle[1]);
        (dc - dr / 2.0).hypot(dr * self.wide) < self.far
    }

    fn closest(&self, from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
        closest(self.round, from, to)
    }

    fn between(&self, from: Pos, to: Pos, start: u32, ticks: u32) -> [f32; 2] {
        wayside(self.round, from, to, part(self.tick, start, ticks))
    }

    fn since(&self, tick: u32) -> f32 {
        (self.tick - tick as f32).max(0.0) / TICKS_PER_SECOND as f32
    }
}

