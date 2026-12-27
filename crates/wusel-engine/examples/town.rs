// SPDX-License-Identifier: GPL-3.0-or-later

//! What stands where in a savegame of Settlers IV, and what was made until when:
//!
//!     town <savegame> [player]
//!
//! `house <type> <x> <y> <number> <done or steps to go> <fields to the first tower>`: numbers grow, so houses
//! with small ones are older (a number is given again when something is gone). `made` lines come from the
//! statistics the savegame keeps of its own player, every three minutes. To learn from how people build.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use wusel_engine::savegame;
use wusel_game::entity::Kind;
use wusel_match::{GameId, Rulebook};
use wusel_match::chronicle::Number;

/// The statistics as a savegame keeps them (`ui::history`).
#[derive(Deserialize)]
#[allow(dead_code)]
struct Sample {
    land: u32,
    civilians: u32,
    material: u32,
    soldiers: u32,
    kills: u32,
    losses: u32,
    lost: u32,
    goods: Vec<u32>,
    free: Vec<u32>,
    made: Vec<u32>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Ring {
    head: i32,
    sub: u32,
    every: u32,
    slots: Vec<Vec<Sample>>,
}

#[derive(Deserialize)]
struct Curves {
    rings: [Ring; 3],
    last: Option<u32>,
}

fn list(all: &[u32]) -> String {
    all.iter().enumerate().filter(|x| *x.1 > 0).map(|(good, n)| format!("{good}:{n}")).collect::<Vec<_>>().join(" ")
}

fn curves(bytes: &[u8]) -> Option<()> {
    let all: Curves = bincode::deserialize(&wusel_net::msg::decompress(bytes)?).ok()?;
    let minute = all.last? / 840;
    for ring in &all.rings {
        let (n, every) = (ring.slots.len() as i32, ring.every.max(1));
        for back in (0..n).rev() {
            let slot = &ring.slots[((ring.head + 2 * n - back) % n) as usize];
            for (p, s) in slot.iter().enumerate() {
                // (the newest step may not be over yet)
                let at = (minute - ring.sub) as i32 - back * every as i32;
                println!("curve {every} minute {at} player {} land {} people {} soldiers {} made {} | has {}", p + 1, s.land, s.civilians, s.soldiers, list(&s.made), list(&s.goods));
            }
        }
    }
    Some(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let from = args.first().context("town <savegame> [player]")?;
    let only = args.get(1).map(|p| p.parse::<u8>()).transpose()?;
    let folder = wusel_match::files::folder(GameId::S4).context("no installation of Settlers IV found")?;
    let rules = wusel_game::rules::Rules::load(&folder, false)?;
    let loaded = savegame::load(Path::new(from), Rulebook { s4: Some(rules.into()), ..Rulebook::default() })?;
    let g = loaded.game.s4().context("not a match of Settlers IV")?;
    println!("tick {} minute {} size {}", g.tick, g.tick / 840, g.world.w);
    for p in (1..=g.players.len() as u8).filter(|p| only.is_none_or(|o| o == *p)) {
        let base = g.entities.of(p).filter(|e| e.alive && matches!(&e.kind, Kind::Building(b) if matches!(b.btype, 46..=48))).min_by_key(|e| e.id).map(|e| e.pos);
        println!("player {p} tribe {} base {:?}", g.tribe_of(p), base.map(|b| (b.x, b.y)));
        let (mut people, mut goods) = (BTreeMap::<u16, u32>::new(), BTreeMap::<u8, u32>::new());
        for e in g.entities.of(p).filter(|e| e.alive) {
            match &e.kind {
                Kind::Building(b) => {
                    let state = b.site.as_ref().map_or("done".into(), |s| format!("{}/{}", s.level_left, s.cost.iter().zip(&s.consumed).map(|(c, u)| u32::from(c.saturating_sub(*u))).sum::<u32>()));
                    println!("house {} {} {} {} {state} {}", b.btype, e.pos.x, e.pos.y, e.id, base.map_or(0, |b| b.dist(e.pos)));
                }
                Kind::Settler(s) => *people.entry(s.stype).or_default() += 1,
                _ => {}
            }
        }
        for e in g.entities.iter().filter(|e| e.alive && g.world.owner_at(e.pos) == p) {
            if let Kind::Pile(x) = &e.kind {
                *goods.entry(x.good).or_default() += u32::from(x.amount);
            }
        }
        println!("people {people:?}\ngoods {goods:?}");
        for n in [Number::Settlers, Number::Soldiers] {
            println!("curve of seconds {:?}", loaded.game.chronicle().curve(p, n).collect::<Vec<_>>());
        }
    }
    curves(&loaded.desk.curves).context("no statistics in it")
}
