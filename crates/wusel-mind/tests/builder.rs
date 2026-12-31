// SPDX-License-Identifier: GPL-3.0-or-later

//! The usual hard computer player of Settlers IV builds by a plan where there is one for its tribe, without
//! anybody choosing that. Needs the files of Settlers IV.

use wusel_match::ai::{Computer, S4_OWN};
use wusel_match::setup::{MapData, Setup, Tribe};
use wusel_match::{GameId, Match, Rulebook, files};

const ROMANS: u8 = 0;
const VIKINGS: u8 = 1;

/// Four computer players: a hard and a normal one with Romans, a hard one with Vikings, a hard one with a plan.
fn begin(goods: u8, options: &[(&str, i32)]) -> Option<Match> {
    let folder = files::folder(GameId::S4)?;
    wusel_mind::play::install();
    let book: Rulebook = std::sync::Arc::new(wusel_game::rules::Rules::load(&folder, false).unwrap()).into();
    // (the game's own maps say who has which tribe)
    let path = std::path::Path::new("RD_JSHPIIH0.s4world");
    let map = MapData::open(GameId::S4, path).unwrap();
    let mut s = Setup::for_map(&map, "RD_JSHPIIH0", "Host", vec![GameId::S4]).unwrap();
    s.goods = goods;
    s.options = options.iter().map(|(key, value)| (key.to_string(), *value)).collect();
    let seats = [(S4_OWN, 3, ROMANS), (S4_OWN, 2, ROMANS), (S4_OWN, 3, VIKINGS), ("plan-romans-full", 3, ROMANS)];
    for (n, (ai, level, number)) in (1..).zip(seats) {
        assert!(s.set_computer(n, Some(Computer::new(ai, level))));
        assert!(s.set_tribe(n, Some(Tribe { game: GameId::S4, number })));
    }
    Some(s.begin(&map, Some(path), &book, 7).unwrap())
}

#[test]
fn a_hard_roman_builds_by_the_plan() {
    let Some(mut m) = begin(2, &[("sturdy_computers", 1)]) else { return };
    let ids = |m: &Match| (1..=4).map(|n| m.computer(n).map(|c| c.ai).unwrap_or_default()).collect::<Vec<_>>();
    assert_eq!(ids(&m), ["plan-romans", S4_OWN, S4_OWN, "plan-romans-full"]);
    // it is called what somebody chose, and has the same start and the same cheats
    let (usual, builds) = (Computer::new(S4_OWN, 3), m.computer(1).unwrap());
    assert_eq!(builds.as_chosen(), usual);
    assert_eq!((builds.own_head(), &builds.cheats), (usual.own_head(), &usual.cheats));
    let chosen = m.computer(4).unwrap();
    assert_eq!(chosen.as_chosen(), chosen, "a plan that somebody chose has its own name");
    // it steers its town
    let mut crew = wusel_match::ai::Crew::default();
    for _ in 0..200 {
        let orders = crew.think(&m);
        m.step(&orders);
    }
    assert!(crew.plans(1, &m).is_some_and(|p| !p.is_empty()) && crew.plans(2, &m).is_none());
}

#[test]
fn and_not_where_the_plan_is_not_made_for() {
    let sturdy = ("sturdy_computers", 1);
    for (goods, options) in [(1, &[sturdy][..]), (3, &[sturdy, ("goal", 3)])] {
        let Some(m) = begin(goods, options) else { return };
        assert_eq!(m.computer(1).unwrap().ai, S4_OWN, "goods {goods}, {options:?}");
    }
    // (the hard one is ours, whatever the rules say of the others)
    assert_eq!(begin(2, &[]).unwrap().computer(1).unwrap().ai, "plan-romans");
}
