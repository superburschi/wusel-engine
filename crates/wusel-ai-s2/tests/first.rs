// SPDX-License-Identifier: GPL-3.0-or-later

//! The first mission of The Settlers I, played to its end by the computer player: with the goods of
//! the original it can be won, and the match notices it. Its world is made from a number, so no
//! files are needed.

use crate::common;
use common::{MINUTE, Table};
use wusel_match::ai::Computer;
use wusel_match::setup::{Device, MapData, Setup, Wish};
use wusel_match::{GameId, Rulebook};
use wusel_s2::data::{BuildingType, Good, Job, SOLDIERS};
use wusel_s2::first::Level;

/// The first mission, with a computer player of this level in the player's place.
fn mission(level: u8, seed: u64) -> Table {
    wusel_ai_s2::register();
    let world = wusel_formats_s1::map::World { number: wusel_formats_s1::mission::MISSIONS[0].map, size: wusel_formats_s1::map::Size::MISSION }.path();
    let map = MapData::open(GameId::S1, &world).unwrap();
    let mut setup = Setup::for_map(&map, "START", "Test", vec![GameId::S1]).unwrap();
    setup.apply(0, Wish::Join { local: 0, name: "P".into(), device: Device::Mouse });
    setup.set_mission(&map, "s1:missions", "1", 0).unwrap();
    assert_eq!(setup.places.len(), 2);
    assert!(setup.places[1].computer.is_some(), "somebody to beat");
    setup.places[0].computer = Some(Computer::new("aijh", level));
    Table::new(setup.begin(&map, Some(&world), &Rulebook::default(), seed).unwrap())
}

fn say(t: &Table, minute: u32) {
    let g = t.m.s2().unwrap();
    for (n, p) in (1..).zip(&g.players) {
        let goods = |list: &[Good]| list.iter().map(|&x| g.goods_in_warehouses(n - 1, x)).collect::<Vec<_>>();
        let knights: u32 = SOLDIERS.iter().map(|&j| p.stock.people[j]).sum();
        eprintln!(
            "{minute:3} player {n}: land {:4} houses {:3} sites {:2} knights {knights:3} free {:3}; boards, stones, wood {:?}; meals {:?}; ore, coal, steel, gold {:?}",
            t.land(n),
            t.buildings(n),
            p.sites.len(),
            g.people_in_warehouses(n - 1, Job::Helper),
            goods(&[Good::Boards, Good::Stones, Good::Wood]),
            goods(&[Good::Fish, Good::Meat, Good::Bread]),
            goods(&[Good::IronOre, Good::Coal, Good::Iron, Good::Coins]),
        );
    }
}

/// Everything the castle of the mission holds, people included.
fn castle(t: &Table, player: u8) -> (Vec<(Good, u32)>, u32) {
    let g = t.m.s2().unwrap();
    let goods = Good::ALL.into_iter().map(|x| (x, g.goods_in_warehouses(player, x))).filter(|x| x.1 > 0).collect();
    (goods, Job::ALL.into_iter().map(|j| g.people_in_warehouses(player, j)).sum())
}

#[test]
fn the_first_mission_can_be_won() {
    let mut t = mission(3, 1);
    // the computer players choose at once where their castles stand
    let g = t.m.s2().unwrap();
    let level = |n: usize| g.players[n].first.map(|f| f.level);
    assert_eq!(level(0), Some(Level { supplies: 35, growth: 30 }));
    assert_eq!(level(1), Some(Level { supplies: 5, growth: 30 }));
    eprintln!("{:?}\n{:?}", castle(&t, 0), castle(&t, 1));
    let mut end = None;
    for minute in (10..=240).step_by(10) {
        t.play(10 * MINUTE);
        say(&t, minute);
        if t.m.s2().unwrap().decided {
            end = Some(minute);
            break;
        }
    }
    let g = t.m.s2().unwrap();
    let built = |n: u8| BuildingType::ALL.into_iter().map(|b| (b, g.count_buildings(n, b))).filter(|b| b.1 != (0, 0)).collect::<Vec<_>>();
    eprintln!("{end:?} minutes; {:?}\n{:?}\nrefused {:?}", built(0), built(1), t.refused);
    assert!(end.is_some() && g.winners.contains(0usize) && !g.winners.contains(1usize), "nobody has won: {end:?}");
}

/// Its opponent beside somebody who only puts his castle there: what the comparison of the two shows every ten
/// minutes. `cargo test -p wusel-ai-s2 --test all -- --ignored --nocapture the_opponent_alone`
#[test]
#[ignore = "for reading, not a check"]
fn the_opponent_alone() {
    let mut t = mission(1, 1);
    t.play(20);
    t.m.set_computer(1, None);
    for minute in 1..=std::env::var("WUSEL_MINUTES").map_or(120, |m| m.parse().unwrap()) {
        t.play(MINUTE);
        if minute % 5 == 0 {
            let g = t.m.s2().unwrap();
            let built = BuildingType::ALL.into_iter().map(|b| (b, g.count_buildings(1, b))).filter(|b| b.1 != (0, 0)).collect::<Vec<_>>();
            let share = |a: usize, b: usize| 100 * a / (a + b).max(1);
            let land = |n: u8| t.land(n) as usize;
            let knights = |n: usize| SOLDIERS.iter().map(|&j| g.players[n].stock.people[j]).sum::<u32>();
            eprintln!(
                "{minute:3} min: land {}:{} = {} %, houses {}:{} = {} %, knights {}:{}; {built:?}",
                land(1), land(2), share(land(2), land(1)), t.buildings(1), t.buildings(2), share(t.buildings(2), t.buildings(1)), knights(0), knights(1),
            );
        }
    }
}

/// In the original it has 2.6 times the land of its castle after a quarter of an hour, four times after half an hour
/// and five times after an hour, by huts alone, and some twenty houses then.
#[test]
fn the_first_opponent_takes_land_with_huts() {
    let mut t = mission(1, 1);
    t.play(20);
    t.m.set_computer(1, None);
    let castle = t.land(2);
    let mut times = |minutes: u32| {
        t.play(minutes * MINUTE);
        (t.land(2) * 10 / castle, t.count(2, BuildingType::Fortress).0)
    };
    let (half, full) = (times(30), times(30));
    assert!(half.0 >= 24 && full.0 >= 36, "{half:?} {full:?}");
    assert_eq!((half.1, full.1), (0, 0), "fortresses");
}
