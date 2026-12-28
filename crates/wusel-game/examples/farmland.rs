//! Where the working area of a farm brings most: many farms of one kind on a plain, each with its area at another
//! place, and what each of them makes in that time.
//!
//! `farmland <minutes> [<reach>] [<seeds>]`: a line for each tribe and kind with the usual place (at the flag), the best
//! ones and what they bring compared with it. `MAP=1` draws the yield of every place, in hundredths of the best one.
//! Vines are not among them: they want a slope, and where that is depends on the map. `ONLY=agave`: one kind.

use std::sync::Arc;
use wusel_formats::map::MapFile;
use wusel_game::entity::{Id, PileRole};
use wusel_game::game::{Command, Game};
use wusel_game::grid::{Pos, Spiral};
use wusel_game::ids::building::{AGAVEFARMERHUT, BEEKEEPERHUT, GRAINFARM, SUNFLOWERFARMERHUT};
use wusel_game::rng::Rand16;
use wusel_game::rules::Rules;
use wusel_game::world::{World, flag, ground};

/// From farm to farm.
const APART: i32 = 46;
const SIZE: u32 = 1024;
const DESERT: u8 = 0x40;

fn main() -> anyhow::Result<()> {
    let a: Vec<u32> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let (minutes, reach, seeds) = (a.first().copied().unwrap_or(30), a.get(1).copied().unwrap_or(12), a.get(2).copied().unwrap_or(2));
    let data = wusel_formats::install::find().expect("the game");
    let rules = Arc::new(Rules::load(&data, false)?);
    let kinds = [
        (0, "Roman grain", GRAINFARM), (1, "Viking grain", GRAINFARM), (1, "Viking honey", BEEKEEPERHUT),
        (2, "Mayan grain", GRAINFARM), (2, "Mayan agave", AGAVEFARMERHUT), (4, "Trojan grain", GRAINFARM), (4, "Trojan sunflowers", SUNFLOWERFARMERHUT),
    ];
    let all: Vec<_> = std::thread::scope(|s| {
        let only = std::env::var("ONLY").unwrap_or_default();
        let runs: Vec<_> = kinds.iter().filter(|k| k.1.contains(&only)).map(|&(tribe, name, btype)| s.spawn({
            let rules = rules.clone();
            move || (name, measure(rules, tribe, btype, minutes, reach, seeds))
        })).collect();
        runs.into_iter().map(|r| r.join().expect("a run")).collect()
    });
    for (name, (usual, radius, mut found)) in all {
        found.sort_by_key(|f| std::cmp::Reverse(f.1));
        let of = |at: (i32, i32)| found.iter().find(|f| f.0 == at).map_or(0, |f| f.1);
        let first = of(usual).max(1);
        let best: Vec<String> = found.iter().take(8).map(|f| format!("{},{} {}%", f.0.0, f.0.1, f.1 * 100 / first)).collect();
        println!("{name}: radius {radius}, at the flag {},{} makes {first}, over the house {}%; best {}", usual.0, usual.1, of((0, 0)) * 100 / first, best.join("  "));
        if std::env::var_os("MAP").is_some() {
            let r = reach as i32;
            let top = found[0].1.max(1);
            for y in -r..=r {
                println!("{:>4} {}", y, (-r..=r).map(|x| found.iter().find(|f| f.0 == (x, y)).map_or("   .".into(), |f| format!("{:>4}", f.1 * 100 / top))).collect::<String>());
            }
        }
    }
    Ok(())
}

type Found = Vec<((i32, i32), u32)>;

fn measure(rules: Arc<Rules>, tribe: u8, btype: u16, minutes: u32, reach: u32, seeds: u32) -> ((i32, i32), i32, Found) {
    let places: Vec<(i32, i32)> = Spiral::get().up_to(reach as usize).iter().map(|e| (e.dx.into(), e.dy.into())).collect();
    let mut made: Found = places.iter().map(|&p| (p, 0)).collect();
    let (mut usual, mut radius) = ((0, 0), 0);
    let columns = (SIZE as i32 - 80) / APART;
    for (part, some) in places.chunks((columns * columns) as usize).enumerate() {
        for seed in 1..=seeds {
            let mut g = plain(rules.clone(), tribe, seed, btype);
            usual = g.first_work_center(1, btype).expect("a farm");
            radius = g.building_info(tribe, btype).expect("a farm").working_area_radius;
            let farms: Vec<Option<Id>> = some.iter().enumerate().map(|(n, &(x, y))| {
                let near = Pos::new(40 + n as i32 % columns * APART, 40 + n as i32 / columns * APART);
                let at = Spiral::get().up_to(8).iter().map(|e| near.offset(e.dx.into(), e.dy.into())).find(|&p| g.check_build(1, btype, p).is_some())?;
                let id = g.place_finished_building(1, btype, at)?;
                let who = g.building_info(tribe, btype)?.inhabitant;
                let p = g.free_cell_near(at.offset(0, 6))?;
                g.spawn_settler(1, who as u16, p);
                g.apply(1, &Command::SetWorkArea { id, at: at.offset(x, y) });
                Some(id)
            }).collect();
            for t in 0..minutes * 60_000 / 71 {
                g.step(&[]);
                // (somebody fetches it before the place in front of the house is full)
                if t % 100 == 0 {
                    for (n, id) in farms.iter().enumerate().filter_map(|(n, id)| Some((n, (*id)?))) {
                        let piles = g.entities.building(id).map(|b| b.piles.clone()).unwrap_or_default();
                        for p in piles {
                            if let Some(p) = g.entities.pile_mut(p).filter(|p| p.role != PileRole::Deliver) {
                                made[part * (columns * columns) as usize + n].1 += u32::from(p.amount);
                                p.amount = 0;
                            }
                        }
                    }
                }
            }
        }
    }
    (usual, radius, made)
}

/// The ground such a farm wants, as far as one sees.
fn plain(rules: Arc<Rules>, tribe: u8, seed: u32, btype: u16) -> Game {
    let p = wusel_game::randmap::Params { seed, size: SIZE, land: 90, players: 1, ..Default::default() };
    let map = MapFile::parse(wusel_game::randmap::generate(&p)).expect("a map");
    let mut g = Game::from_map_with_tribes(&map, rules, &[tribe]).expect("a match");
    g.rng = Rand16::new(seed * 7919);
    g.entities = Default::default();
    g.sched = Default::default();
    g.mil = Default::default();
    g.animals = Default::default();
    g.tweaks.towers_decide_later = true;
    let edge = |w: &World, i: usize, n: i32| w.near_edge(w.pos(i), n);
    for i in 0..g.world.cells() {
        let w = &mut g.world;
        w.height[i] = 20;
        w.ground[i] = if btype == AGAVEFARMERHUT { DESERT } else { ground::GRASS };
        w.shade[i] = 8;
        w.flags[i] = if edge(w, i, 1) { flag::BLOCKED } else { 0 };
        (w.map_obj[i], w.deco[i], w.deco_stage[i], w.pile[i], w.resource[i]) = (0, 0, 3, 0, 0);
        w.walk[i] = wusel_game::world::cost::NORMAL;
        w.owner[i] = u8::from(!edge(w, i, 12));
    }
    g.players[0].beds = 1_000_000;
    g.tweaks.settler_limit = 2;
    g.rebuild_tiling();
    g.rebuild_border();
    g
}

