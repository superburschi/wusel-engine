// SPDX-License-Identifier: GPL-3.0-or-later

//! `WarriorsLib`: the words of a second library that maps for the Settlers United plugin use, the
//! S4 WarriorsLib by MuffinMario and Gemil. Names and what they do as its description says; the
//! rest is this engine's own.
//!
//! `SelectWarriors` answers a list of those who were found. (There it is a number that only `Send`
//! understands; a script cannot do anything else with either.)

use super::*;
use crate::game::Command;
use crate::orders::mv;
use crate::specialists::is_specialist;

/// The state of the library whose words these are.
pub(super) const ABOUT: [(&str, &str); 4] =
    [("VERSION", "1.4.0"), ("MAJOR_VERSION", "1"), ("MINOR_VERSION", "4"), ("AUTHOR", "MuffinMario & Gemil")];

/// Ways of going; the numbers are those of [`mv`], and one to stop.
pub(super) const WAYS: [(&str, i32); 5] = [
    ("MOVE_FORWARDS", 0),
    ("MOVE_PATROL", mv::PATROL as i32),
    ("MOVE_ACCUMULATE", mv::APPEND as i32),
    ("MOVE_WATCH", mv::FORCED as i32),
    ("MOVE_STOP", STOP),
];
const STOP: i32 = mv::GUARD as i32;

/// `WarriorsLib.Resources`, from 0 on.
pub(super) const RESOURCES: [&str; 8] = ["FISH", "COAL_ORE", "IRON_ORE", "GOLD_ORE", "SULFUR_ORE", "STONE_ORE", "STONE", "WOOD"];

/// Where the names of the players stand.
pub(super) const NAMES: &str = "_PLAYERS";

/// `SelectWarriors(x, y, radius, player, type)` → a list, or nothing if nobody is there.
pub(super) fn select(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let what = things::Asked { player: a.i(3), kinds: things::MOVING, stype: a.i(4), with_inside: false };
    // (its circle ends one step before the radius)
    let all = things::around(g, what, (a.i(0), a.i(1)), a.i(2) - 1);
    if a.i(2) < 1 || all.is_empty() {
        return none();
    }
    let t = l.new_table();
    listed(l, Some(t.clone()), all);
    vec![t]
}

/// `Send(list, x, y, way = MOVE_FORWARDS)`: as if their player had clicked there.
pub(super) fn send(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let group = a.v(0);
    let (to, way) = (Pos::new(a.i(1), a.i(2)), a.opt(3, 0));
    if !matches!(group, Value::Table(_)) || !g.world.inside(to) {
        return none();
    }
    let mut ids: Vec<Id> = Vec::new();
    for k in 1..=g.world.cells() as i32 {
        let Some(id) = l.get(&group, &Value::Num(k.into())).to_num() else { break };
        ids.push(id as Id);
    }
    // (whoever has died since, or changed sides, is no part of it any more)
    let Some(player) = ids.iter().find_map(|&id| g.entities.get(id).filter(|e| e.alive).map(|e| e.owner)) else { return none() };
    ids.retain(|&id| g.entities.get(id).is_some_and(|e| e.alive && e.owner == player));
    let (vehicles, ids): (Vec<Id>, Vec<Id>) = ids.into_iter().partition(|&id| g.entities.vehicle(id).is_some());
    let kind = |g: &Game, id: Id| g.entities.settler(id).map_or(0, |s| s.stype);
    if way == STOP {
        // everybody stays where he is: soldiers on guard, all others without work
        for id in ids {
            let Some(to) = g.entities.get(id).map(|e| e.pos) else { continue };
            let flags = if is_specialist(kind(g, id)) { mv::FORCED } else { mv::GUARD };
            g.apply(0, &Command::MoveUnits { player, ids: vec![id], to, flags });
        }
        g.apply(0, &Command::StopVehicles { player, ids: vehicles });
        return none();
    }
    let (dark, ids): (Vec<Id>, Vec<Id>) = ids.into_iter().partition(|&id| kind(g, id) == crate::dark::DARK_GARDENER);
    g.apply(0, &Command::MoveUnits { player, ids, to, flags: way.clamp(0, 7) as u8 });
    g.apply(0, &Command::DarkWork { player, ids: dark, at: to });
    g.apply(0, &Command::MoveVehicles { player, ids: vehicles, to });
    none()
}

/// `isHuman(player)`
pub(super) fn is_human(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    b(!g.script.is_computer(a.i(0)))
}

/// `getPlayerName(player)`: as everybody in the match reads it, so it is the same everywhere.
pub(super) fn player_name(_: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let lib = l.get_global("WarriorsLib");
    let names = l.get_field(&lib, NAMES);
    let name = match names {
        Value::Table(_) => l.get(&names, &Value::Num(a.i(0).into())),
        _ => Value::Nil,
    };
    vec![if matches!(name, Value::Str(_)) { name } else { Value::str(&format!("Player {}", a.i(0))) }]
}

/// The arguments without the player at place `k`, if the building is theirs.
fn owned<'a>(g: &Game, a: &A<'a>, k: usize) -> Option<A<'a>> {
    let id = a.id(g, 0)?;
    let is_theirs = g.entities.get(id).is_some_and(|e| i32::from(e.owner) == a.i(k));
    is_theirs.then(|| A(&a.0[..k.min(a.0.len())]))
}

/// `RecruitWarriors(barracks, type, amount, player)`: so many more or fewer, 0 none at all, 100 for ever.
pub(super) fn recruit(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let Some(own) = owned(g, a, 3) else { return none() };
    if own.i(2) == 0 {
        buildings::recruit(g, l, &A(&[own.v(0), own.v(1), Value::Num(-100.0)]));
    } else {
        buildings::recruit(g, l, &own);
    }
    none()
}

/// `GarrisonWarriors(building, player)`
pub(super) fn fill(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    if let Some(own) = owned(g, a, 1) {
        buildings::fill(g, l, &own);
    }
    none()
}

/// `UnGarrisonWarriors(building, column, bowman, player)`: the one in that column goes out, −1 as
/// many as can be spared. (Here it is one of his kind; they are alike but for their rank.)
pub(super) fn empty(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    if let Some(own) = owned(g, a, 3) {
        let many = if own.i(1) < 0 { -1.0 } else { 1.0 };
        buildings::empty(g, l, &A(&[own.v(0), Value::Num(many), own.v(2)]));
    }
    none()
}

/// `SetTradingRoute(from, to, player)`
pub(super) fn set_route(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    if let Some(own) = owned(g, a, 2) {
        buildings::set_route(g, l, &own);
    }
    none()
}

/// `TradeGood(building, good, amount, player)`
pub(super) fn trade(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    if let Some(own) = owned(g, a, 3) {
        buildings::trade(g, l, &own);
    }
    none()
}

/// `StoreGood(building, good, enable, player)`
pub(super) fn store(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    if let Some(own) = owned(g, a, 3) {
        buildings::store(g, l, &own);
    }
    none()
}

/// `SetBuildingWorkarea(building, x, y, player)`
pub(super) fn set_work_area(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    if let Some(own) = owned(g, a, 3) {
        buildings::set_work_area(g, l, &own);
    }
    none()
}

/// `GetBuildingIdAt(x, y)`, 0 if there is none.
pub(super) fn building_at(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    let any = things::Asked { player: -1, kinds: things::BUILDING, stype: -1, with_inside: false };
    n(things::around(g, any, (a.i(0), a.i(1)), 0).first().map_or(0, |&id| id as i32))
}

/// How much lies in these places, of the kind that stands at argument `k` or of all.
fn amount(g: &Game, a: &A, k: usize, places: Vec<Pos>) -> Vec<Value> {
    let kind = a.is_num(k).then(|| a.i(k));
    let here = |c: Pos| g.world.resource[g.world.idx(c)];
    let all = places.into_iter().map(here).filter(|r| kind.is_none_or(|k| i32::from(r >> 4) == k));
    n(all.map(|r| i32::from(r & 15)).sum())
}

/// `GetResourceCountAt(x, y, kind = all)`
pub(super) fn resource_at(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    let at = Pos::new(a.i(0), a.i(1));
    let there = if g.world.inside(at) { vec![at] } else { Vec::new() };
    amount(g, a, 2, there)
}

/// `GetResourceCountInArea(x, y, radius, kind = all)`
pub(super) fn resource_around(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    let is_there = valid_xy(g, a.i(0), a.i(1)) && a.i(2) > 0;
    let places = if is_there { g.spiral_area(a.i(0), a.i(1), (a.i(2) - 1).min(74)) } else { Vec::new() };
    amount(g, a, 3, places)
}
