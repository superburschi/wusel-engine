// SPDX-License-Identifier: GPL-3.0-or-later
// Names, arguments and answers: the script library of the Settlers United plugin, MIT,
// Copyright (c) 2021 Settlers United.

//! What a script sets for the rest of its match: an axis that new towers claim no land beyond, the
//! strength everybody begins with, and `SU.GameData`, numbers of the game's files. All of it lies in
//! the tables of the script, which every saved state has; [`Kept`] is what the rules read, made
//! again from there after loading.
//!
//! `SU.GameData` can change what this engine takes from those files. Where it has a number of its
//! own instead (how fast somebody walks), or none, nothing changes, and the answer says so (−1).

use super::*;
use crate::military::bt;
use crate::rules::Rules;
use std::sync::Arc;

/// Where it lies in `SU`.
const AXIS: &str = "_AXIS";
const STRENGTH: &str = "_STRENGTH";
const DATA: &str = "_DATA";

/// Most numbers a script can change. (There are not so many.)
const MOST: usize = 20_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    /// `SU.Axis`, 0: none.
    axis: u8,
    /// As in a match of so many players, 0: as it is.
    strength: u8,
    /// Kind of table, tribe, type, field, value.
    data: Vec<[i32; 5]>,
}

impl Game {
    /// `c` is beyond the axis that a script lets nobody build over, as `player` sees it. (Not
    /// before the first tick: what a map gives to a player is theirs.)
    pub(crate) fn walled(&self, player: u8, c: Pos) -> bool {
        let Some(p) = self.players.get(usize::from(player).wrapping_sub(1)) else { return false };
        let (w, h) = (self.world.w, self.world.h);
        let side = |c: Pos| match self.script.kept.axis {
            1 => (c.x <= c.y, false),
            2 => (c.x + c.y < w, false),
            3 => (c.x <= c.y, c.x + c.y < w),
            4 => (c.y <= h / 2, false),
            5 => (c.x <= w / 2, false),
            6 => (c.y <= h / 2, c.x <= w / 2),
            _ => (false, false),
        };
        self.script.kept.axis != 0 && self.tick > 0 && self.world.inside(p.start) && side(c) != side(p.start)
    }

    /// For how many players the strength at the beginning is, if a script has said it.
    pub(crate) fn strength_as_for(&self) -> Option<usize> {
        Some(usize::from(self.script.kept.strength)).filter(|n| *n > 0)
    }

    /// After loading: everything again that the script had set.
    pub(crate) fn recall_kept(&mut self) {
        let Some(l) = self.script.lua.as_ref() else { return };
        let su = l.get_global("SU");
        let number = |t: &Value, k: &str| l.get_field(t, k).to_num().map_or(0, |n| n as i32);
        let mut kept =
            Kept { axis: number(&su, AXIS).clamp(0, 6) as u8, strength: number(&su, STRENGTH).clamp(0, 255) as u8, data: Vec::new() };
        let list = l.get_field(&su, DATA);
        for i in 1..=MOST {
            let Value::Str(line) = l.get(&list, &Value::Num(i as f64)) else { break };
            let all: Vec<i32> = line.to_string_lossy().split(' ').filter_map(|n| n.parse().ok()).collect();
            kept.data.extend(<[i32; 5]>::try_from(all));
        }
        if let Some(rules) = self.rules.as_mut().filter(|_| !kept.data.is_empty()) {
            let rules = Arc::make_mut(rules);
            for &[kind, tribe, of, field, v] in &kept.data {
                set(rules, kind, tribe, of, field, v);
            }
        }
        self.script.kept = kept;
    }
}

/// `BlockToweringOverAxis(enable, axis)`: from now on new towers take no land beyond it.
pub(super) fn block_axis(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let axis = if a.i(0) != 0 && (0..=6).contains(&a.i(1)) { a.i(1) } else { 0 };
    let su = l.get_global("SU");
    l.set_field(&su, AXIS, Value::Num(axis.into()));
    g.script.kept.axis = axis as u8;
    none()
}

/// `SetFightingStrengthBaseValuePerNumberOfPlayers(n)`: everybody begins as strong as in a match of
/// so many, −1 as in this one.
pub(super) fn strength_for(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let n = a.i(0);
    if n == -1 || n > 0 {
        let n = n.clamp(0, 255);
        let su = l.get_global("SU");
        l.set_field(&su, STRENGTH, Value::Num(n.into()));
        g.script.kept.strength = n as u8;
        g.recompute_strength();
    }
    none()
}

// ---------------------------------------------------------------- numbers of the files

const BUILDING: i32 = 0;
const OBJECT: i32 = 1;
const SETTLER: i32 = 2;
const VEHICLE: i32 = 3;

/// The size of a tower, as `Numbers::territory` has them.
fn tower(of: i32) -> Option<usize> {
    [bt::SMALL_TOWER, bt::BIG_TOWER, bt::CASTLE].iter().position(|t| i32::from(*t) == of)
}

fn field(kind: i32, field: i32) -> &'static str {
    let all = [names::BUILDING_FIELDS, names::OBJECT_FIELDS, names::SETTLER_FIELDS, names::VEHICLE_FIELDS];
    all.get(kind as usize).and_then(|f| f.get(usize::try_from(field).ok()?)).copied().unwrap_or_default()
}

/// What the files say, or what a script has made of it.
fn get(r: &Rules, kind: i32, tribe: i32, of: i32, f: i32) -> Option<i32> {
    let name = field(kind, f);
    let t = usize::try_from(tribe).ok()?;
    Some(match kind {
        BUILDING => {
            let b = r.data.buildings.get(t)?.get(&of)?;
            match name {
                "IHOTSPOTX" => b.hotspot.0,
                "IHOTSPOTY" => b.hotspot.1,
                "STONE" => b.stone,
                "BOARDS" => b.boards,
                "GOLD" => b.gold,
                "BUILDERNUMBER" => b.builders.len() as i32,
                "FLAG_XOFFSET" => b.flag.0,
                "FLAG_YOFFSET" => b.flag.1,
                "DOOR_XOFFSET" => b.door.0,
                "DOOR_YOFFSET" => b.door.1,
                "WORKINGPOS_XOFFSET" => b.working_pos.0.into(),
                "WORKINGPOS_YOFFSET" => b.working_pos.1.into(),
                "MINIFLAG_XOFFSET" => b.miniflag.0,
                "MINIFLAG_YOFFSET" => b.miniflag.1,
                "PILENUMBER" => b.piles.len() as i32,
                "SETTLERNUMBER" => b.soldiers.len() as i32,
                "SETTLERTOPCOUNT" => b.soldiers.iter().filter(|s| s.top).count() as i32,
                "SETTLERBOTTOMCOUNT" => b.soldiers.iter().filter(|s| !s.top).count() as i32,
                "PATCHSETTLERSLOT" => b.patch_settler_slot,
                "INHABITANT" => b.inhabitant,
                "TOOL" => b.tool,
                "PRODUCTIONDELAY" => b.production_delay,
                "SEARCHTYPE" => b.search_type,
                "KIND" => b.house_kind,
                "INFLUENCERADIUS" => tower(of).map_or(b.influence_radius, |k| r.numbers.territory[k]),
                "EXPLORERRADIUS" => b.explorer_radius,
                "WORKINGAREARADIUS" => b.working_area_radius,
                "DUMMYVALUE" => b.dummy,
                "HITPOINTS" => b.hitpoints,
                "ARMOR" => b.armor,
                _ => return None,
            }
        }
        OBJECT => {
            let o = r.data.objects.get(&of)?;
            match name {
                "TOTALBLOCKINGRINGS" => o.blocking,
                "HASPINGPONG" => o.ping_pong.into(),
                _ => return None,
            }
        }
        SETTLER => {
            let s = r.data.settlers.get(t)?.get(&of)?;
            match name {
                "ROLE" => s.role,
                "SPEED" => s.speed,
                "HEALTH" => s.health,
                "DAMAGE" => s.damage,
                "ARMOR" => s.armor,
                "TOOL" => s.tool,
                "MISC" => s.misc,
                _ => return None,
            }
        }
        VEHICLE => {
            let v = r.data.vehicles.get(t)?.get(&of)?;
            match name {
                "BOARDS" => v.boards,
                "IRONBARS" => v.iron,
                "HITPOINTS" => v.hitpoints,
                "ARMOR" => v.armor,
                "DAMAGE" => v.damage,
                "READYTOFIREDELAY" => v.fire_delay,
                "MAXAMMO" => v.max_ammo,
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// Sets a number that the rules read from there, within what they can work with. `false`: it is
/// none, or there is nothing like that.
fn set(r: &mut Rules, kind: i32, tribe: i32, of: i32, f: i32, v: i32) -> bool {
    let name = field(kind, f);
    let Ok(t) = usize::try_from(tribe) else { return false };
    let small = v.clamp(0, 255);
    let place = match kind {
        BUILDING => {
            if let ("INFLUENCERADIUS", Some(k)) = (name, tower(of)) {
                r.numbers.territory[k] = v.clamp(10, 45);
                return true;
            }
            let Some(b) = r.data.buildings.get_mut(t).and_then(|b| b.get_mut(&of)) else { return false };
            match name {
                "STONE" => (&mut b.stone, small),
                "BOARDS" => (&mut b.boards, small),
                "GOLD" => (&mut b.gold, small),
                "HITPOINTS" => (&mut b.hitpoints, v.clamp(4, 100_000)),
                "ARMOR" => (&mut b.armor, small),
                "PRODUCTIONDELAY" => (&mut b.production_delay, small),
                "WORKINGAREARADIUS" if b.working_area_radius > 0 => (&mut b.working_area_radius, v.clamp(1, 60)),
                "DUMMYVALUE" => (&mut b.dummy, small),
                _ => return false,
            }
        }
        SETTLER => {
            let Some(s) = r.data.settlers.get_mut(t).and_then(|s| s.get_mut(&of)) else { return false };
            match name {
                "HEALTH" => (&mut s.health, v.clamp(1, 30_000)),
                "DAMAGE" => (&mut s.damage, v.clamp(0, 30_000)),
                "ARMOR" => (&mut s.armor, small),
                "MISC" => (&mut s.misc, v.clamp(0, 30_000)),
                _ => return false,
            }
        }
        VEHICLE => {
            let Some(m) = r.data.vehicles.get_mut(t).and_then(|m| m.get_mut(&of)) else { return false };
            match name {
                "BOARDS" => (&mut m.boards, small),
                "IRONBARS" => (&mut m.iron, small),
                "HITPOINTS" => (&mut m.hitpoints, v.clamp(4, 100_000)),
                "ARMOR" => (&mut m.armor, small),
                "DAMAGE" => (&mut m.damage, v.clamp(0, 30_000)),
                "READYTOFIREDELAY" => (&mut m.fire_delay, v.clamp(1, 1000)),
                "MAXAMMO" => (&mut m.max_ammo, small),
                _ => return false,
            }
        }
        _ => return false,
    };
    *place.0 = place.1;
    true
}

/// `Set…Info(tribe, type, field, value)`: 1, or −1 if it changes nothing. Tribe −1 is all of them.
fn change(g: &mut Game, l: &mut Lua, kind: i32, tribe: i32, a: &A) -> Vec<Value> {
    let (of, f, v) = (a.i(0), a.i(1), a.i(2));
    let Some(rules) = g.rules.as_mut() else { return n(-1) };
    let all = if tribe == -1 { 0..rules.data.buildings.len() as i32 } else { tribe..tribe.saturating_add(1) };
    let rules = Arc::make_mut(rules);
    let done: Vec<i32> = all.filter(|&t| set(rules, kind, t, of, f, v)).collect();
    let su = l.get_global("SU");
    let mut list = l.get_field(&su, DATA);
    if !done.is_empty() && !matches!(list, Value::Table(_)) {
        list = l.new_table();
        l.set_field(&su, DATA, list.clone());
    }
    let data = &mut g.script.kept.data;
    for &t in &done {
        let new = [kind, t, of, f, v];
        let at = data.iter().position(|d| d[..4] == new[..4]).unwrap_or(data.len());
        if at < data.len() {
            data[at] = new;
        } else if at < MOST {
            data.push(new);
        } else {
            break;
        }
        l.set(&list, Value::Num(at as f64 + 1.0), Value::str(&new.map(|n| n.to_string()).join(" ")));
    }
    n(if done.is_empty() { -1 } else { 1 })
}

fn rest<'a>(a: &A<'a>) -> A<'a> {
    A(a.0.get(1..).unwrap_or_default())
}

pub(super) fn building(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    n(get(&g.rules(), BUILDING, a.i(0), a.i(1), a.i(2)).unwrap_or(-1))
}

pub(super) fn object(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    n(get(&g.rules(), OBJECT, 0, a.i(0), a.i(1)).unwrap_or(-1))
}

pub(super) fn settler(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    n(get(&g.rules(), SETTLER, a.i(0), a.i(1), a.i(2)).unwrap_or(-1))
}

pub(super) fn vehicle(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    n(get(&g.rules(), VEHICLE, a.i(0), a.i(1), a.i(2)).unwrap_or(-1))
}

pub(super) fn set_building(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    change(g, l, BUILDING, a.i(0), &rest(a))
}

/// What blocks the ground lies in the land already.
pub(super) fn set_object(_: &mut Game, _: &mut Lua, _: &A) -> Vec<Value> {
    n(-1)
}

pub(super) fn set_settler(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    change(g, l, SETTLER, a.i(0), &rest(a))
}

pub(super) fn set_vehicle(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    change(g, l, VEHICLE, a.i(0), &rest(a))
}
