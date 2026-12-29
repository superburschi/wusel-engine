// SPDX-License-Identifier: GPL-3.0-or-later

//! A match of The Settlers IV, told to the [`Stage`]. Whoever plays it says in the numbers of its files what is
//! there ([`Told`]): of the land and all that stands on it only what is new since the last time, of everything
//! else what is near the camera.

pub mod objects;
pub mod words;

use std::collections::BTreeSet;

use anyhow::Result;
use wusel_gpu::gpu::Gpu;
use wusel_gpu3d::crowd::Crowd;
use wusel_gpu3d::{Cloud, Place, Renderer, Terrain};
use wusel_land::{Cover, Ground as Kind, Land, Shape, Yard};

use crate::Ground;
use crate::cast::everybody;
use crate::gait::{Actor, Table, digest, towards};
use crate::houses::{Fit, Old, yard};
use crate::maps::{self, Country, FOURTH as SCALE, Game, Scale, Sort, What};
use crate::set::Found;
use crate::sizes;
use crate::stage::{Building, SINKS, Stage, State, falls};
use crate::stock::{Put, Stock, Wanted};
use crate::terms::{Doing, Folk, House as Home, Machine, Puff, Ware, Who, casting};
use crate::view::{Played, Realm, Sources, load};
use crate::wild;
use objects::Shown;

type Node = (i32, i32);

/// The land as it is now. Nodes are counted row by row.
pub trait Fields {
    fn height(&self, node: usize) -> u8;

    /// The number of its ground, and whether the Dark Tribe has it
    fn ground(&self, node: usize) -> (u8, bool);

    /// What stands there by the numbers of the files, and how far it has grown; 0 is nothing
    fn object(&self, node: usize) -> (u16, u8);

    /// From 0 (somebody of the player sees it) to 7 (nobody has ever seen it)
    fn fog(&self, node: usize) -> u8;

    /// Whose border stone is there: the player's number, or 0
    fn border(&self, node: usize) -> u8;
}

/// Which nodes are different now. One may be told more than once, or although nothing has happened there.
#[derive(Clone, Debug, Default)]
pub struct Changed {
    pub heights: Vec<u32>,
    pub grounds: Vec<u32>,
    pub objects: Vec<u32>,
    pub borders: Vec<u32>,
    pub fog: Vec<u32>,
}

/// How far a house is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Built {
    /// Its ground is not level yet
    Levelling,
    /// How much of the scaffold and of the house is there, from 0 to 1
    Rising([f32; 2]),
    Done,
    /// Only shown at the place where the player may build it
    Planned,
}

#[derive(Clone, Copy, Debug)]
pub struct House {
    pub id: u32,
    pub node: (u16, u16),
    pub tribe: u8,
    pub kind: u16,
    /// The player's number
    pub owner: u8,
    /// The picture of the flat view: its left upper corner from the node, and its size
    pub picture: ([i16; 2], [i16; 2]),
    pub built: Built,
    /// Seconds since its people began to work, and how long that takes
    pub work: Option<(f32, f32)>,
    pub stopped: bool,
    /// For those in which soldiers live
    pub soldiers: Option<u8>,
    /// How many smokes rise from it because of its damage
    pub hurt: u8,
    /// Somebody of the player sees it now
    pub seen: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Person {
    pub id: u64,
    /// The type as in the files
    pub kind: u16,
    pub tribe: u8,
    pub owner: u8,
    /// Column and row, also between them
    pub at: [f32; 2],
    /// So many pixels away from there on the flat picture
    pub aside: [f32; 2],
    pub dir: u8,
    /// The number of the movement in the files; 0 if none
    pub movement: u16,
    pub walks: bool,
    /// Whether the movement is made, or somebody only waits with what belongs to it
    pub works: bool,
    /// Seconds since the movement began
    pub since: f32,
    /// The good carried
    pub good: u8,
    /// The house in which this one works
    pub home: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Pile {
    pub node: (u16, u16),
    pub aside: [f32; 2],
    pub good: u8,
    pub amount: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Craft {
    Warship,
    Ferry,
    Transport,
    Machine,
    Cart,
    Manakopter,
}

#[derive(Clone, Copy, Debug)]
pub struct Vehicle {
    pub id: u64,
    pub kind: Craft,
    pub tribe: u8,
    pub owner: u8,
    pub at: [f32; 2],
    /// Which way it looks, in directions: 1.5 is between south-east and south-west
    pub dir: f32,
    pub walks: bool,
    pub loaded: bool,
    /// How much of it is there, from 0 to 1
    pub done: f32,
    /// Seconds since it shot
    pub fired: Option<f32>,
    /// Up in the air
    pub flies: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Animal {
    pub id: u64,
    pub kind: u16,
    pub at: [f32; 2],
    pub dir: u8,
    pub walks: bool,
    pub dead: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missile {
    Arrow,
    Stone,
    Magic,
}

/// Something that is thrown or shot.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub id: u64,
    pub kind: Missile,
    pub from: [f32; 2],
    pub to: [f32; 2],
    /// How much of its way it has flown
    pub part: f32,
    pub size: f32,
}

/// Something that happens once, in the air or on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Effect {
    pub id: u64,
    pub puff: Puff,
    pub at: [f32; 2],
    pub high: f32,
    pub size: f32,
}

/// Everything that the match says for one picture.
pub struct Told<'a> {
    /// Seconds of the match
    pub time: f32,
    /// How many columns and rows, and how far a row is shifted for whoever goes over the edge, if one can
    pub size: (u16, u16, Option<i32>),
    pub fields: &'a dyn Fields,
    pub changed: Changed,
    /// Colour and tribe of each player, the first one at 0
    pub players: &'a [([u8; 3], u8)],
    /// All of them, however far they are
    pub houses: Vec<House>,
    pub people: Vec<Person>,
    pub piles: Vec<Pile>,
    pub vehicles: Vec<Vehicle>,
    pub animals: Vec<Animal>,
    pub shots: Vec<Shot>,
    pub effects: Vec<Effect>,
    /// What the camera looks at, and how far around it something has to be shown
    pub about: ([f32; 2], f32),
}

/// What the player may choose about it.
#[derive(Clone, Debug, Default)]
pub struct Choice {
    /// Who shows whom, before the usual order
    pub folks: Vec<(Folk, Folk)>,
    /// Two peoples of a match don't look alike, if there are enough
    pub apart: bool,
}

/// A house that stands somewhere, or did just now.
struct Stood {
    stamp: u32,
    node: Node,
    kind: (Folk, Home),
    home: usize,
    fit: Fit,
    yard: Option<Yard>,
    owner: [u8; 3],
    seen: bool,
    /// Was there anything but a sign before it was gone?
    walls: bool,
    /// When it was gone
    gone: Option<f32>,
}

/// What stands on a node.
#[derive(Clone, Default)]
struct Plot {
    object: (u16, u8),
    border: u8,
    put: Vec<Put>,
}

/// A tree that somebody has cut down.
#[derive(Clone, Copy)]
struct Felled {
    began: f32,
    /// How far it has rotted
    sunk: f32,
    what: What,
}

pub struct Fourth {
    shape: Shape,
    cast: Vec<(Folk, Folk)>,
    stamp: u32,
    colors: Vec<[u8; 3]>,
    plots: Vec<Plot>,
    /// Those that have to be looked at again
    fresh: Vec<u32>,
    levels: Vec<f32>,
    ends: [f32; 2],
    fog: Vec<u8>,
    hidden: Vec<bool>,
    flat: f32,
    known: Option<Vec<u8>>,
    /// Changes of the land wait here until the next ones are made, and since when
    waiting: BTreeSet<u32>,
    turning: BTreeSet<u32>,
    learnt: bool,
    made: f32,
    houses: Table<u32, Stood>,
    /// Level ground that is given back, and that is made
    yards: [Vec<Yard>; 2],
    /// Who works in which house, and for how long by now
    busy: Table<u32, (Who, f32)>,
    /// Which houses are in each square of so many nodes
    near: Table<(i32, i32), Vec<u32>>,
    /// Trees that fall or lie, and since when
    felled: Table<u32, Felled>,
}

/// Seconds between two changes of the land.
const PACE: f32 = 0.2;
/// Nodes along a side of the squares in which houses are looked for.
const SQUARE: i32 = 8;
/// Seconds after which nothing is left of a house.
const RUINS: f32 = 9.0;
/// How large people are against those of the second game, whose houses are the same.
const LARGE: f32 = 1.3;
/// How large border stones are against those of the second game.
const POST: f32 = 0.5;
/// From this step of the fog on nothing is to be seen but the ground, and hardly that.
const UNSEEN: u8 = 6;
/// How bright the ground is in each step of it.
const BRIGHT: [u8; 8] = [255, 215, 170, 128, 85, 45, 15, 0];
const AROUND: [Node; 7] = [(0, 0), (1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1)];

/// What stands somewhere, as a number for [`Stage::stand`].
#[derive(Clone, Copy)]
enum At {
    House,
    Sign,
    Ruin,
    Pile,
    Fire,
}

fn spot(which: u64, at: At) -> u64 {
    which << 3 | at as u64
}

/// One of the six directions, or something in between.
fn way(shape: &Shape, dir: f32) -> f32 {
    let way = |dir: usize| {
        let [x, z] = shape.place([(1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1)][dir % 6]);
        let far = x.hypot(z);
        [x / far, z / far]
    };
    let (low, part) = (dir.floor(), dir - dir.floor());
    let ([a, b], [c, d]) = (way(low as usize), way(low as usize + 1));
    towards([a + (c - a) * part, b + (d - b) * part])
}

fn node_of(shape: &Shape, index: usize) -> Node {
    (index as i32 % shape.columns, index as i32 / shape.columns)
}

/// The names of all that may grow, lie or drive about there.
fn names() -> impl Iterator<Item = &'static str> + Send {
    let own = ["stubble", "wheat", "vines", "granite", "heap", "grass", "fern", "whiteflowers", "flowers", "pebbles", "branch"];
    let all: BTreeSet<_> = objects::names().chain(own).chain(["arrow"]).collect();
    all.into_iter()
}

/// The machine or cart of a people, and seconds a shot of it takes.
fn machine(kind: Craft, folk: Folk) -> Option<(Machine, f32)> {
    use Machine::*;
    Some(match (kind, folk) {
        (Craft::Machine, Folk::Viking) => (HammerMachine, 3.0),
        (Craft::Machine, Folk::Mayan) => (StoneMachine, 2.4),
        (Craft::Machine, Folk::Trojan) => (Ballista, 2.6),
        (Craft::Machine, _) => (Catapult, 3.0),
        (Craft::Cart, Folk::Viking) => (VikingCart, 0.0),
        (Craft::Cart, Folk::Mayan) => (MayanCart, 0.0),
        (Craft::Cart, Folk::Trojan) => (TrojanCart, 0.0),
        (Craft::Cart, _) => (RomanCart, 0.0),
        (Craft::Manakopter, _) => (Manakopter, 0.0),
        _ => return None,
    })
}

impl Played<Fourth> {
    pub fn fourth(gpu: &Gpu, renderer: Renderer, sources: &Sources, told: &Told, choice: &Choice) -> Result<Played<Fourth>> {
        let folks: Vec<Folk> = told.players.iter().map(|(_, tribe)| words::folk(*tribe)).collect::<BTreeSet<_>>().into_iter().collect();
        let there: Vec<_> = sources.sets.folks().into_iter().collect();
        let cast = casting(&folks, &there, &choice.folks, choice.apart);
        let machines: BTreeSet<_> =
            folks.iter().flat_map(|folk| [Craft::Machine, Craft::Cart, Craft::Manakopter].into_iter().filter_map(|kind| machine(kind, *folk))).map(|m| m.0).collect();
        let folks: BTreeSet<_> = cast.iter().map(|(_, by)| *by).collect();
        let houses = folks.iter().flat_map(|folk| words::houses().map(|house| (*folk, house))).collect();
        let wanted = Wanted { houses, folks, alive: true };
        let mut all = everybody(&wanted.folks);
        all.extend(machines.into_iter().map(Who::Machine));
        let loaded = load(gpu, &renderer, sources, (&wanted, names(), (1.0, Country::Green)), &all)?;
        let (realm, land) = Fourth::new(told, cast);
        Ok(Played::of(gpu, renderer, loaded, realm, land))
    }

    /// Has to be called for every picture.
    pub fn tell(&mut self, told: &Told) {
        self.realm.show(told, &mut self.show.terrain, &mut self.show.crowd, &mut self.stage);
    }
}

impl Realm for Fourth {
    fn shape(&self) -> &Shape {
        &self.shape
    }

    fn scale(&self) -> Scale {
        SCALE
    }

    fn node(&self, x: u16, y: u16) -> Node {
        (x.into(), y.into())
    }

    fn nearest(&self, [x, z]: [f32; 2]) -> (u16, u16) {
        let [column, row] = self.shape.grid(x, z);
        let spot = self.shape.spot(column, row);
        let nearest = (0..3).max_by(|a, b| spot.near[*a].total_cmp(&spot.near[*b])).unwrap_or(0);
        let (x, y) = node_of(&self.shape, self.shape.index(spot.corners[nearest]));
        (x as u16, y as u16)
    }

    fn levels(&self) -> &[f32] {
        &self.levels
    }

    fn ends(&self) -> [f32; 2] {
        self.ends
    }

    fn boxes<'a>(&'a self, stock: &'a Stock) -> Box<dyn Iterator<Item = ((u16, u16), Place, [[f32; 3]; 2])> + 'a> {
        let there = self.houses.values().filter(|h| h.gone.is_none() && h.walls);
        Box::new(there.map(|h| ((h.node.0 as u16, h.node.1 as u16), self.place(stock, h), stock.homes[h.home].home.ends)))
    }

    fn known(&mut self) -> Option<Vec<u8>> {
        self.known.take()
    }
}

impl Fourth {
    fn new(told: &Told, cast: Vec<(Folk, Folk)>) -> (Fourth, Land) {
        let (columns, rows, round) = told.size;
        let shape = Shape { columns: columns.into(), rows: rows.into(), field: SCALE.field, round };
        let nodes = shape.nodes();
        let fields = told.fields;
        let mut heights: Vec<u8> = (0..nodes).map(|i| fields.height(i)).collect();
        let middle = heights.len() / 2;
        let flat = f32::from(*heights.select_nth_unstable(middle).1) * SCALE.rise();
        let mut fourth = Fourth {
            shape,
            cast,
            stamp: 0,
            colors: Vec::new(),
            plots: vec![Plot::default(); nodes],
            fresh: (0..nodes as u32).collect(),
            levels: Vec::new(),
            ends: [0.0; 2],
            fog: (0..nodes).map(|i| fields.fog(i)).collect(),
            hidden: vec![false; nodes],
            flat,
            known: None,
            waiting: BTreeSet::new(),
            turning: BTreeSet::new(),
            learnt: true,
            made: f32::MIN,
            houses: Table::default(),
            yards: Default::default(),
            busy: Table::default(),
            near: Table::default(),
            felled: Table::default(),
        };
        fourth.hidden = (0..nodes).map(|i| fourth.amid(i)).collect();
        let heights = (0..nodes).map(|i| fourth.rise(fields, i)).collect();
        let cover = Cover::Nodes((0..nodes).map(|i| ground(fields, i)).collect());
        let tree = |i: &usize| matches!(objects::object(fields.object(*i).0, fields.object(*i).1), Shown::Stands(what) if what.sort == Sort::Tree);
        let woods: Vec<Node> = (0..nodes).filter(tree).map(|i| node_of(&shape, i)).collect();
        (fourth, Land::new(shape, heights, cover, &woods))
    }

    /// Whether a node lies amid what nobody has seen.
    fn amid(&self, index: usize) -> bool {
        let (c, r) = node_of(&self.shape, index);
        AROUND.iter().all(|(dc, dr)| self.fog[self.shape.index((c + dc, r + dr))] >= UNSEEN)
    }

    fn rise(&self, fields: &dyn Fields, node: usize) -> f32 {
        if self.hidden[node] { self.flat } else { f32::from(fields.height(node)) * SCALE.rise() }
    }

    fn by(&self, tribe: u8) -> Folk {
        let folk = words::folk(tribe);
        self.cast.iter().find(|(f, _)| *f == folk).or(self.cast.first()).map_or(folk, |(_, by)| *by)
    }

    fn color(&self, player: u8) -> [u8; 3] {
        self.colors.get(usize::from(player).wrapping_sub(1)).copied().unwrap_or([200; 3])
    }

    fn place(&self, stock: &Stock, stood: &Stood) -> Place {
        let [x, z] = self.shape.place(stood.node);
        let level = self.levels[self.shape.index(stood.node)];
        Place::new([x + stood.fit.off[0], level, z + stood.fit.off[1]], stock.homes[stood.home].home.turn, stood.fit.scale)
    }

    fn show(&mut self, told: &Told, terrain: &mut Terrain, crowd: &mut Crowd, stage: &mut Stage) {
        self.stamp = self.stamp.wrapping_add(1);
        if self.colors.len() != told.players.len() || self.colors.iter().zip(told.players).any(|(was, is)| *was != is.0) {
            self.colors = told.players.iter().map(|p| p.0).collect();
            self.fresh.extend(0..self.plots.len() as u32);
        }
        self.see(told);
        self.settle(told, &stage.stock);
        self.follow(told, terrain);
        let land = terrain.land();
        stage.begin(told.time);
        self.busy.clear();
        self.renew(told, land, stage);
        let ground = Ground(land);
        for pile in &told.piles {
            self.pile(stage, ground, pile);
        }
        for person in &told.people {
            self.person(stage, ground, person);
        }
        for house in &told.houses {
            self.house(told, stage, house);
        }
        self.ruins(told, stage);
        for vehicle in &told.vehicles {
            self.vehicle(stage, ground, vehicle);
        }
        for animal in &told.animals {
            let Some(beast) = words::beast(animal.kind) else { continue };
            let doing = if animal.dead { Doing::Die } else if animal.walks { Doing::Walk } else { Doing::Stand };
            let actor = Actor::new(Who::Beast(beast), self.shape.at(animal.at[0], animal.at[1]), way(&self.shape, animal.dir.into()), [255; 3]);
            stage.person(&Actor { id: Some(1 << 40 | animal.id), ..actor.doing(doing, 0.0, None) }, ground);
        }
        for shot in &told.shots {
            self.shot(stage, ground, shot);
        }
        for effect in &told.effects {
            let [x, z] = self.shape.at(effect.at[0], effect.at[1]);
            if let Some(puff) = stage.air.as_ref().and_then(|air| air.puff(effect.puff)) {
                let at = [x, ground.height(x, z) + effect.high, z];
                stage.blows(digest((effect.id, 77)), Cloud { size: effect.size, ..Cloud::new(puff, at, 0.0, effect.id as u32) });
            }
        }
        self.fall(told, stage);
        stage.end(crowd);
    }

    /// Takes over what the player knows of the land.
    fn see(&mut self, told: &Told) {
        for node in &told.changed.fog {
            let i = *node as usize;
            let fog = told.fields.fog(i);
            let was = std::mem::replace(&mut self.fog[i], fog);
            self.learnt |= was != fog;
            if (was >= UNSEEN) != (fog >= UNSEEN) {
                self.fresh.push(*node);
                let (c, r) = node_of(&self.shape, i);
                for (dc, dr) in AROUND {
                    let i = self.shape.index((c + dc, r + dr));
                    let amid = self.amid(i);
                    if std::mem::replace(&mut self.hidden[i], amid) != amid {
                        self.waiting.insert(i as u32);
                    }
                }
            }
        }
        self.waiting.extend(&told.changed.heights);
        self.turning.extend(&told.changed.grounds);
        self.fresh.extend(told.changed.objects.iter().chain(&told.changed.borders));
    }

    /// Which houses are there by now, and which are gone.
    fn settle(&mut self, told: &Told, stock: &Stock) {
        let old = Old::new(SCALE.pixels, self.shape.field);
        for house in &told.houses {
            let Some(kind) = words::house(house.kind).map(|h| (self.by(house.tribe), h)) else { continue };
            let owner = self.color(house.owner);
            let node = self.node(house.node.0, house.node.1);
            if self.houses.get(&house.id).is_none_or(|h| h.kind != kind || h.node != node || h.gone.is_some()) {
                let Some(home) = stock.home(kind.0, kind.1) else { continue };
                let (from, size) = house.picture;
                let fit = Fit::new(Game::Fourth, &old, &sizes::Kind { name: "", size, from, house: kind.1 }, &stock.homes[home].home);
                self.forget(house.id);
                let stood = Stood { stamp: 0, node, kind, home, fit, yard: None, owner, seen: false, walls: false, gone: None };
                self.houses.insert(house.id, stood);
                for square in self.squares(node, fit.wide) {
                    self.near.entry(square).or_default().push(house.id);
                }
            }
            let Some(stood) = self.houses.get_mut(&house.id) else { continue };
            (stood.stamp, stood.owner, stood.seen) = (self.stamp, owner, house.seen);
            stood.walls = match house.built {
                Built::Levelling => false,
                Built::Rising([frame, walls]) => frame + walls > 0.0,
                Built::Done => true,
                // (it leaves nothing behind)
                Built::Planned => false,
            };
            if stood.yard.is_none() && !matches!(house.built, Built::Levelling | Built::Planned) {
                let yard = yard(Game::Fourth, &self.shape, node, &stood.fit);
                stood.yard = Some(yard);
                self.yards[1].push(yard);
            }
        }
        let mut over = Vec::new();
        for (id, stood) in self.houses.iter_mut().filter(|(_, h)| h.stamp != self.stamp) {
            let since = told.time - *stood.gone.get_or_insert(told.time);
            // (what nobody has seen falling in is just not there; and in a replay time also goes back)
            if !(stood.seen && stood.walls && (0.0..RUINS).contains(&since)) {
                over.push(*id);
            }
        }
        for id in over {
            self.forget(id);
        }
    }

    /// The squares of nodes that a house reaches into.
    fn squares(&self, (c, r): Node, wide: f32) -> BTreeSet<Node> {
        let far = (wide / self.shape.field) as i32 / 2 + 3;
        let at = |dc: i32, dr: i32| {
            let (c, r) = node_of(&self.shape, self.shape.index((c + dc, r + dr)));
            (c.div_euclid(SQUARE), r.div_euclid(SQUARE))
        };
        let steps = || (-far..=far).step_by(SQUARE as usize / 2).chain([far]);
        steps().flat_map(|dr| steps().map(move |dc| at(dc, dr))).collect()
    }

    fn forget(&mut self, id: u32) {
        let Some(stood) = self.houses.remove(&id) else { return };
        for square in self.squares(stood.node, stood.fit.wide) {
            if let Some(ids) = self.near.get_mut(&square) {
                ids.retain(|i| *i != id);
            }
        }
        if let Some(yard) = stood.yard {
            // (it may not even have been levelled yet)
            match self.yards[1].iter().position(|y| *y == yard) {
                Some(i) => drop(self.yards[1].swap_remove(i)),
                None => self.yards[0].push(yard),
            }
        }
    }

    /// Brings the land to where the match is, but not for every picture: each time the card gets new ground.
    fn follow(&mut self, told: &Told, terrain: &mut Terrain) {
        let first = self.levels.is_empty();
        if !first && (0.0..PACE).contains(&(told.time - self.made)) {
            return;
        }
        if std::mem::take(&mut self.learnt) {
            self.known = Some(self.fog.iter().map(|f| BRIGHT[usize::from(*f).min(7)]).collect());
        }
        let shape = self.shape;
        let mut moved: Vec<(Node, i32)> = Vec::new();
        let mut near = |node: u32, far| {
            let node = node_of(&shape, node as usize);
            moved.push((node, far));
            node
        };
        let raised: Vec<(Node, f32)> = std::mem::take(&mut self.waiting).into_iter().map(|i| (near(i, 2), self.rise(told.fields, i as usize))).collect();
        let turned: Vec<(Node, Kind)> = std::mem::take(&mut self.turning).into_iter().map(|i| (near(i, 1), ground(told.fields, i as usize))).collect();
        let [old, new] = std::mem::take(&mut self.yards);
        for yard in old.iter().chain(&new) {
            let [c, r] = shape.grid(yard.at[0], yard.at[1]);
            moved.push(((c.round() as i32, r.round() as i32), (yard.wide * 1.5 / shape.field) as i32 + 3));
        }
        if !moved.is_empty() {
            terrain.change(move |land: &mut Land| {
                land.raze(&old);
                land.raise(&raised);
                for (node, to) in &turned {
                    land.turn(*node, [*to; 2]);
                }
                land.build(&new);
            });
            self.made = told.time;
        }
        let ground = Ground(terrain.land());
        let level = |i: usize| {
            let [x, z] = shape.place(node_of(&shape, i));
            ground.height(x, z)
        };
        if first {
            self.levels = (0..shape.nodes()).map(level).collect();
            self.ends = self.levels.iter().fold([f32::MAX, f32::MIN], |[low, high], l| [low.min(*l), high.max(*l)]);
            return;
        }
        let around = moved.iter().flat_map(|((c, r), far)| (-far..=*far).flat_map(move |dr| (-far..=*far).map(move |dc| (c + dc, r + dr))));
        let mut around: Vec<usize> = around.map(|node| shape.index(node)).collect();
        around.sort_unstable();
        around.dedup();
        for i in around {
            let level = level(i);
            self.ends = [self.ends[0].min(level), self.ends[1].max(level)];
            // (what grows by itself doesn't where the ground is worn)
            if std::mem::replace(&mut self.levels[i], level) != level || self.plots[i].object.0 == 0 {
                self.fresh.push(i as u32);
            }
        }
    }

    /// Looks again at what stands where something has changed.
    fn renew(&mut self, told: &Told, land: &Land, stage: &mut Stage) {
        let mut fresh = std::mem::take(&mut self.fresh);
        fresh.sort_unstable();
        fresh.dedup();
        let mut changes = [Vec::new(), Vec::new()];
        for index in fresh {
            let i = index as usize;
            let (object, border) = if self.fog[i] >= UNSEEN { ((0, 0), 0) } else { (told.fields.object(i), told.fields.border(i)) };
            let was = self.plots[i].object;
            let put = self.grows(told, (land, &stage.stock), index, (was, object), border);
            let plot = &mut self.plots[i];
            (plot.object, plot.border) = (object, border);
            if plot.put != put {
                changes[0].append(&mut plot.put);
                changes[1].extend(&put);
                plot.put = put;
            }
        }
        let [old, new] = changes;
        if !(old.is_empty() && new.is_empty()) {
            stage.instead(old, new);
        }
    }

    fn grows(&mut self, told: &Told, (land, stock): (&Land, &Stock), index: u32, (was, object): ((u16, u8), (u16, u8)), border: u8) -> Vec<Put> {
        let node = node_of(&self.shape, index as usize);
        let ([x, z], level, ground) = (self.shape.place(node), self.levels[index as usize], Ground(land));
        let put = |what: &What, which, at| wild::put(stock.nature(what.file), what, which, at, Country::Green);
        let mut puts = Vec::new();
        let shown = if object.0 == 0 || self.fog[index as usize] >= UNSEEN { Shown::Nothing } else { objects::object(object.0, object.1) };
        if !matches!(shown, Shown::Falls(_) | Shown::Lies(_)) {
            self.felled.remove(&index);
        }
        match shown {
            Shown::Stands(what) if what.file == maps::STUBBLE => {
                // (flat as it is, it has to follow the ground)
                puts.extend((0..).zip(maps::tufts()).filter_map(|(i, [dx, dz])| {
                    let [x, z] = [x + dx * what.size, z + dz * what.size];
                    put(&what, index.wrapping_mul(16).wrapping_add(i), [x, ground.height(x, z), z])
                }));
            }
            Shown::Stands(What { sort: Sort::Flag(whose), .. }) => puts.extend(stock.flag([x, level, z], self.color(whose as u8 + 1))),
            Shown::Stands(what) => puts.extend(put(&what, index, [x, level, z])),
            Shown::Falls(what) | Shown::Lies(what) => {
                let falls = matches!(shown, Shown::Falls(_));
                // (who comes later finds it on the ground)
                let began = if falls && was.0 == object.0 { told.time } else { told.time - 100.0 };
                let sunk = f32::from(object.1.saturating_sub(5)) * 0.12;
                self.felled.entry(index).and_modify(|f| f.sunk = sunk).or_insert(Felled { began, sunk, what });
            }
            Shown::Sign(found, much) => puts.extend(stock.sign(found, much).map(|kind| (kind, Place::new([x, level, z], 0.0, 0.8)))),
            Shown::Nothing | Shown::Unknown => {
                let what = if border == 0 { maps::sown(land, node, Country::Green) } else { None };
                puts.extend(what.and_then(|what| put(&what, index, [x, level, z])));
            }
        }
        if border > 0 {
            // (beside what stands there)
            let aside = if object.0 == 0 { 0.0 } else { 0.55 };
            let [x, z] = [x - aside, z + aside];
            let sea = land.water(x, z).is_some_and(|water| water > land.height(x, z) + 0.1);
            puts.extend(stock.border([x, ground.height(x, z), z], POST, sea, self.color(border)));
        }
        puts
    }

    /// Trees that fall over, and lie there until the earth has them back.
    fn fall(&mut self, told: &Told, stage: &mut Stage) {
        for (index, tree) in &self.felled {
            let [x, z] = self.shape.place(node_of(&self.shape, *index as usize));
            let at = [x, self.levels[*index as usize] - tree.sunk, z];
            if self.far(told, [x, z]) > 0.0 {
                continue;
            }
            if let Some(put) = wild::put(stage.stock.nature(tree.what.file), &tree.what, *index, at, Country::Green) {
                let (angle, side) = (falls((told.time - tree.began).max(0.0), 1.5), wusel_land::chance(index.wrapping_mul(31) + 7) * std::f32::consts::TAU);
                stage.leans(put, [angle * side.cos(), angle * side.sin()]);
            }
        }
    }

    /// How far something is outside of what has to be shown.
    fn far(&self, told: &Told, at: [f32; 2]) -> f32 {
        let [dx, dz] = self.shape.way(told.about.0, at);
        dx.hypot(dz) - told.about.1
    }

    fn house(&self, told: &Told, stage: &mut Stage, house: &House) {
        let Some(stood) = self.houses.get(&house.id).filter(|h| h.gone.is_none() && h.seen) else { return };
        let place = self.place(&stage.stock, stood);
        if self.far(told, [place.at[0], place.at[2]]) > stood.fit.wide {
            return;
        }
        let mut seen = Building::new(spot(house.id.into(), At::House), stood.home, place, stood.owner);
        match house.built {
            Built::Levelling => {
                let at = self.place(&stage.stock, stood).at;
                let key = digest(at.map(f32::to_bits));
                return stage.stand(spot(house.id.into(), At::Sign), key, |stock, puts| puts.extend(stock.sign(Found::Nothing, 0).map(|kind| (kind, Place::new(at, 0.0, 0.8)))));
            }
            Built::Rising([frame, walls]) => seen.state = State::Rising { frame, walls },
            Built::Planned => {}
            Built::Done => {
                let busy = self.busy.get(&house.id);
                // (a movement is over sooner or later, but a house goes on)
                seen.work = house.work.or(busy.map(|(_, since)| (since.rem_euclid(WORKS), WORKS)));
                seen.worker = busy.map(|(who, _)| *who).or_else(|| stage.stock.homes[stood.home].house.trade().map(|trade| Who::Person(self.by(house.tribe), trade)));
                seen.open = busy.is_some();
                seen.lively = if seen.work.is_some() { 1.0 } else { 0.0 };
                seen.soldiers = house.soldiers.map(|many| (many, None));
                seen.stopped = house.stopped;
            }
        }
        stage.house(&seen);
        if house.hurt > 0 {
            self.smokes(stage, house, stood, &place);
        }
    }

    /// What rises from a house that has been hit: the worse, the more.
    fn smokes(&self, stage: &mut Stage, house: &House, stood: &Stood, place: &Place) {
        let [low, high] = stage.stock.homes[stood.home].home.ends;
        for i in 0..u32::from(house.hurt.min(6)) {
            let [a, b] = [0, 1].map(|n| 0.25 + 0.5 * wusel_land::chance(house.id.wrapping_mul(16).wrapping_add(i * 2 + n)));
            // (every second one burns once it is bad)
            let burns = house.hurt >= 3 && i % 2 == 0;
            let at = place.on([low[0] + (high[0] - low[0]) * a, high[1] * if burns { 0.35 } else { 0.6 }, low[2] + (high[2] - low[2]) * b]);
            let puff = if burns { Puff::Flames } else { Puff::Reek };
            if let Some(effect) = stage.air.as_ref().and_then(|air| air.puff(puff)) {
                stage.blows(digest((spot(house.id.into(), At::Fire), i)), Cloud { size: if burns { 1.0 } else { 0.6 }, ..Cloud::new(effect, at, 0.0, house.id ^ i) });
            }
        }
    }

    /// Houses that fall in, and what is left of them for a while.
    fn ruins(&self, told: &Told, stage: &mut Stage) {
        for (id, stood) in &self.houses {
            let Some(since) = stood.gone.map(|gone| (told.time - gone).max(0.0)) else { continue };
            let place = self.place(&stage.stock, stood);
            if self.far(told, [place.at[0], place.at[2]]) > stood.fit.wide {
                continue;
            }
            if since * SINKS < 1.0 {
                let state = State::Sinking(since);
                stage.house(&Building { state, ..Building::new(spot((*id).into(), At::House), stood.home, place, stood.owner) });
            }
            let size = match stood.fit.wide {
                ..5.0 => 0,
                5.0..8.0 => 1,
                _ => 2,
            };
            if since * SINKS > 0.7 {
                stage.stand(spot((*id).into(), At::Ruin), digest(place.at.map(f32::to_bits)), |stock, puts| puts.extend(stock.ruin(stood.kind.0, &place, size)));
            }
            if since < RUINS * 0.6 {
                for i in 0..3 + size as u32 * 2 {
                    let (out, turn) = (stood.fit.wide * 0.3 * ((i as f32 + 0.5) / 7.0).sqrt(), i as f32 * 2.4);
                    let at = [place.at[0] + out * turn.cos(), place.at[1], place.at[2] + out * turn.sin()];
                    if let Some(effect) = stage.air.as_ref().and_then(|air| air.puff(if i == 0 { Puff::Reek } else { Puff::Flames })) {
                        stage.blows(digest((spot((*id).into(), At::Ruin), i)), Cloud { size: 0.9, ..Cloud::new(effect, at, 0.0, id ^ i) });
                    }
                }
            }
        }
    }

    /// Pixels of the flat picture on the ground.
    fn aside(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [wide, high] = SCALE.pixels;
        [x * self.shape.field / wide, y / high * self.shape.place((0, 1))[1]]
    }

    /// The house in whose walls a place is, and the nearest place beside them. Houses here are larger than the
    /// room that the match keeps free for them.
    fn walls(&self, stock: &Stock, [x, z]: [f32; 2]) -> Option<(u32, [f32; 2])> {
        let [c, r] = self.shape.grid(x, z);
        let (c, r) = node_of(&self.shape, self.shape.index((c.round() as i32, r.round() as i32)));
        let ids = self.near.get(&(c.div_euclid(SQUARE), r.div_euclid(SQUARE)))?;
        ids.iter().find_map(|id| {
            let stood = self.houses.get(id).filter(|h| h.walls && h.gone.is_none())?;
            let place = self.place(stock, stood);
            let [low, high] = stock.homes[stood.home].home.ends;
            let [dx, dz] = self.shape.way([place.at[0], place.at[2]], [x, z]);
            let [x, _, z] = place.within([dx, 0.0, dz]);
            // (roofs reach over the walls)
            let ends = [[low[0] * 0.85, high[0] * 0.85], [low[2] * 0.85, high[2] * 0.85]];
            if !(ends[0][0]..ends[0][1]).contains(&x) || !(ends[1][0]..ends[1][1]).contains(&z) {
                return None;
            }
            let ways = [(x - ends[0][0], [ends[0][0], z]), (ends[0][1] - x, [ends[0][1], z]), (z - ends[1][0], [x, ends[1][0]]), (ends[1][1] - z, [x, ends[1][1]])];
            let [x, z] = ways.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))?.1;
            let [x, _, z] = place.on([x, 0.0, z]);
            Some((*id, [x, z]))
        })
    }

    fn person(&mut self, stage: &mut Stage, ground: Ground, person: &Person) {
        let folk = self.by(person.tribe);
        let who = words::trade(person.kind).map_or(Who::Donkey, |trade| Who::Person(folk, trade));
        let act = words::movement(person.movement);
        let ([x, z], [dx, dz]) = (self.shape.at(person.at[0], person.at[1]), self.aside(person.aside));
        let mut at = [x + dx, z + dz];
        let works = person.works && !person.walks;
        if let Some((house, beside)) = self.walls(&stage.stock, at) {
            if works && person.home == Some(house) {
                self.busy.insert(house, (who, person.since));
                return;
            }
            at = beside;
        }
        let doing = match act.doing {
            _ if person.walks => Doing::Walk,
            Some(doing) if works => doing,
            _ => Doing::Stand,
        };
        let holds = words::weapon(person.kind).or(act.holds).or_else(|| words::ware(person.good));
        let actor = Actor::new(who, at, way(&self.shape, person.dir.into()), self.color(person.owner)).doing(doing, person.since, None).holds(holds);
        // (the better a soldier, the taller)
        let size = LARGE * (1.0 + 0.04 * f32::from(words::rank(person.kind).saturating_sub(1)));
        stage.person(&Actor { id: Some(person.id), size, ..actor }, ground);
    }

    fn pile(&self, stage: &mut Stage, ground: Ground, pile: &Pile) {
        let Some(ware) = words::ware(pile.good) else { return };
        let ([x, z], [dx, dz]) = (self.shape.place(self.node(pile.node.0, pile.node.1)), self.aside(pile.aside));
        let mut at = [x + dx, z + dz];
        if let Some((_, beside)) = self.walls(&stage.stock, at) {
            at = beside;
        }
        let which = digest((pile.node, pile.aside.map(f32::to_bits), pile.good));
        let level = ground.height(at[0], at[1]);
        let key = digest((pile.amount, at.map(f32::to_bits), level.to_bits()));
        stage.stand(spot(which >> 3, At::Pile), key, |stock, puts| {
            // (heaps lie around a flag; this one has its place for itself)
            let Some((_, first)) = stock.ware(ware, (0, 0), at, |_, _| level) else { return };
            let middle = [2.0 * at[0] - first.at[0], 2.0 * at[1] - first.at[2]];
            puts.extend((0..usize::from(pile.amount)).filter_map(|number| stock.ware(ware, (number, 0), middle, |x, z| ground.height(x, z))));
        });
    }

    fn vehicle(&self, stage: &mut Stage, ground: Ground, vehicle: &Vehicle) {
        let folk = self.by(vehicle.tribe);
        let (at, turn, owner) = (self.shape.at(vehicle.at[0], vehicle.at[1]), way(&self.shape, vehicle.dir), self.color(vehicle.owner));
        let height = ground.height(at[0], at[1]);
        let ship = match vehicle.kind {
            Craft::Warship => 0.7,
            Craft::Transport => 0.75,
            Craft::Ferry => 0.6,
            Craft::Machine | Craft::Cart | Craft::Manakopter => return self.drives(stage, ground, vehicle, Actor::new(Who::Boat, at, turn, owner)),
        };
        let who = Who::Ship(folk);
        if vehicle.done < 1.0 {
            return stage.dock(who, Place::new([at[0], height, at[1]], turn, ship).owned(owner), vehicle.done);
        }
        let doing = if vehicle.walks { Doing::Walk } else { Doing::Stand };
        let actor = Actor::new(who, at, turn, owner).doing(doing, 0.0, None).holds(vehicle.loaded.then_some(Ware::Cargo));
        stage.person(&Actor { id: Some(1 << 41 | vehicle.id), size: ship, ..actor }, ground);
    }

    /// What goes on wheels or flies; `actor` is where it is.
    fn drives(&self, stage: &mut Stage, ground: Ground, vehicle: &Vehicle, actor: Actor) {
        let Some((machine, shoots)) = machine(vehicle.kind, words::folk(vehicle.tribe)) else { return };
        let doing = |doing| actor.doing(doing, 0.0, None);
        let does = match vehicle.fired {
            Some(since) if since < shoots => actor.doing(Doing::Shoot, since, Some(shoots)),
            // (its screw turns fast)
            _ if vehicle.walks || vehicle.flies => doing(Doing::Walk),
            _ => doing(Doing::Stand),
        };
        let up = if vehicle.flies { FLIES } else { 0.0 };
        stage.person(&Actor { who: Who::Machine(machine), id: Some(1 << 41 | vehicle.id), up, ..does }, ground);
        if vehicle.kind == Craft::Cart {
            // The donkey is in the shafts
            let ([x, z], (sin, cos)) = (actor.at, actor.turn.sin_cos());
            let at = [x - sin * SHAFTS, z + cos * SHAFTS];
            let does = doing(if vehicle.walks { Doing::Walk } else { Doing::Stand });
            stage.person(&Actor { who: Who::Donkey, id: Some(1 << 42 | vehicle.id), at, ..does }, ground);
        }
    }

    fn shot(&self, stage: &mut Stage, ground: Ground, shot: &Shot) {
        let [from, to] = [shot.from, shot.to].map(|at| self.shape.at(at[0], at[1]));
        let [dx, dz] = self.shape.way(from, to);
        let (far, part) = (dx.hypot(dz), shot.part.clamp(0.0, 1.0));
        let ([low, high], [x, z]) = ([from, [from[0] + dx, from[1] + dz]].map(|[x, z]| ground.height(x, z) + 1.4), [from[0] + dx * part, from[1] + dz * part]);
        // Stones fly high, arrows nearly straight
        let bow = if shot.kind == Missile::Stone { 0.35 } else { 0.12 } * far;
        let at = [x, low + (high - low) * part + 4.0 * part * (1.0 - part) * bow, z];
        let key = digest((shot.id, 78));
        match shot.kind {
            Missile::Magic => {
                if let Some(effect) = stage.air.as_ref().and_then(|air| air.puff(Puff::Shot)) {
                    stage.blows(key, Cloud { size: shot.size, ..Cloud::new(effect, at, 0.0, key as u32) });
                }
            }
            Missile::Stone => {
                let stone = What { size: 0.3 * shot.size, left: Some(0.0), ..maps::rock("heap", 1.0) };
                if let Some(put) = wild::put(stage.stock.nature(stone.file), &stone, key as u32, at, Country::Green) {
                    stage.leans(put, [part * 9.0, part * 5.0]);
                }
            }
            Missile::Arrow => {
                if let Some((kind, mut place)) = wild::put(stage.stock.nature("arrow"), &maps::made("arrow", shot.size), 0, at, Country::Green) {
                    let climbs = (high - low + 4.0 * (1.0 - 2.0 * part) * bow) / far.max(0.1);
                    place.turn = towards([dx, dz]);
                    stage.leans((kind, place), [0.0, -climbs.atan()]);
                }
            }
        }
    }
}

fn ground(fields: &dyn Fields, node: usize) -> Kind {
    match fields.ground(node) {
        (_, true) => Kind::Lava,
        (kind, _) => maps::ground(kind),
    }
}

/// Seconds in which a house does its work once, as long as somebody is at it.
const WORKS: f32 = 8.0;
/// How high a manakopter flies.
const FLIES: f32 = 5.0;
/// Units from the middle of a cart to its donkey.
const SHAFTS: f32 = 1.6;
