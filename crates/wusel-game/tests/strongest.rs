// SPDX-License-Identifier: GPL-3.0-or-later

//! A tower is filled with the strongest soldiers near by. On a real map; skipped without the game's data.

use std::sync::Arc;

use wusel_formats::{install, map::MapFile};
use wusel_game::entity::Id;
use wusel_game::game::{Command, Game};
use wusel_game::military::{TowerOp, level};
use wusel_game::strongest::{Filling, Next, Post};

/// A tower of player 1 with room for both kinds, two weak ones of each in it and nobody else about.
fn tower() -> Option<(Game, Id)> {
    let d = install::find()?;
    let map = MapFile::open(&d.join("Map/Multiplayer/Issos Brawl.map")).inspect_err(|e| eprintln!("skipped: Issos Brawl: {e}")).ok()?;
    let rules = Arc::new(wusel_game::rules::Rules::load(&d, false).unwrap());
    let mut g = Game::from_map(&map, rules).unwrap();
    let mine = |g: &Game, id: Id| g.entities.get(id).is_some_and(|e| e.alive && e.owner == 1);
    let tower = g.mil.towers.keys().copied().filter(|&id| mine(&g, id)).max_by_key(|id| g.mil.towers[id].slots.len()).unwrap();
    let about: Vec<Id> = g.mil.units.keys().copied().filter(|&id| g.unit(id).is_some_and(|u| !u.inside)).collect();
    for id in about {
        g.remove_from_map(id);
    }
    let room = g.post(tower, &[]).unwrap().room;
    assert!(room[0] >= 2 && room[1] >= 2, "{room:?}");
    // (whoever the map puts in is of the lowest level from now on)
    for id in g.mil.towers[&tower].slots.clone().into_iter().filter(|id| *id != 0) {
        let s = g.entities.settler_mut(id).unwrap();
        s.stype = if s.stype >= 32 { 32 } else { 29 };
    }
    for stype in [29, 32] {
        for _ in 0..12 {
            soldier(&mut g, tower, stype);
        }
    }
    g.step(&[(1, Command::TowerCommand { id: tower, op: TowerOp::Fill })]);
    for _ in 0..3000 {
        g.step(&[]);
    }
    let post = g.post(tower, &[]).unwrap();
    assert_eq!([post.inside[0].len(), post.inside[1].len()], room);
    let left: Vec<Id> = g.mil.units.keys().copied().filter(|&id| mine(&g, id) && g.unit(id).is_some_and(|u| u.free())).collect();
    for id in left {
        g.remove_from_map(id);
    }
    Some((g, tower))
}

fn soldier(g: &mut Game, tower: Id, stype: u16) -> Id {
    let at = g.entities.get(tower).unwrap().pos.offset(12, 12);
    let p = g.free_cell_near(at).unwrap();
    let id = g.spawn_settler(1, stype, p).unwrap();
    g.make_unit(id);
    id
}

fn levels(g: &Game, tower: Id) -> [Vec<u8>; 2] {
    g.post(tower, &[]).unwrap().inside.map(|ids| {
        let mut all: Vec<u8> = ids.iter().map(|&id| level(g.entities.settler(id).unwrap().stype)).collect();
        all.sort_unstable();
        all
    })
}

/// Play until it is over; the tower is never empty and never belongs to nobody.
fn fill(g: &mut Game, tower: Id) {
    let mut filling = Filling::new(g, tower).unwrap();
    for _ in 0..12_100 {
        let mut orders = Vec::new();
        let on = filling.go_on(g, &[], &mut orders);
        let orders: Vec<_> = orders.into_iter().map(|c| (1, c)).collect();
        g.step(&orders);
        assert!(g.mil.towers[&tower].slots.iter().any(|s| *s != 0), "empty at {}", g.tick);
        if !on {
            return;
        }
    }
    panic!("it never ends");
}

#[test]
fn the_strongest_replace_the_weaker_ones() {
    let Some((mut g, t)) = tower() else { return };
    let room = g.post(t, &[]).unwrap().room;
    let strong: Vec<Id> = [31, 34].into_iter().flat_map(|s| [s; 2]).map(|s| soldier(&mut g, t, s)).collect();
    let weak = soldier(&mut g, t, 29);
    fill(&mut g, t);
    for id in strong {
        assert!(g.mil.towers[&t].slots.contains(&id));
    }
    assert!(!g.mil.towers[&t].slots.contains(&weak));
    for (kind, levels) in levels(&g, t).iter().enumerate() {
        assert_eq!(levels.len(), room[kind]);
        assert_eq!(levels.iter().filter(|l| **l == 3).count(), 2);
    }
    // once more: nothing happens
    let mut orders = Vec::new();
    assert!(!Filling::new(&g, t).unwrap().go_on(&g, &[], &mut orders));
    assert!(orders.is_empty(), "{orders:?}");
}

#[test]
fn all_places_can_be_exchanged() {
    let Some((mut g, t)) = tower() else { return };
    for _ in 0..12 {
        soldier(&mut g, t, 31);
        soldier(&mut g, t, 34);
    }
    fill(&mut g, t);
    assert!(levels(&g, t).iter().flatten().all(|l| *l == 3), "{:?}", levels(&g, t));
}

#[test]
fn of_the_same_level_the_healthier_one_is_stronger() {
    let Some((mut g, t)) = tower() else { return };
    let hurt = *g.mil.towers[&t].slots.iter().find(|s| **s != 0).unwrap();
    assert!(g.post(t, &[]).unwrap().next(true).is_none());
    g.entities.get_mut(hurt).unwrap().health = 5;
    let kind = usize::from(g.entities.settler(hurt).unwrap().stype >= 32);
    let whole = soldier(&mut g, t, [29, 32][kind]);
    let post = g.post(t, &[]).unwrap();
    assert_eq!((&post.weak[kind], &post.better[kind]), (&vec![hurt], &vec![whole]));
}

#[test]
fn who_is_busy_stays_where_he_is() {
    let Some((mut g, t)) = tower() else { return };
    let grouped = soldier(&mut g, t, 31);
    let marching = soldier(&mut g, t, 31);
    let far = g.entities.get(marching).unwrap().pos.offset(20, 0);
    g.step(&[
        (1, Command::SetGroup { player: 1, group: 1, ids: vec![grouped] }),
        (1, Command::MoveUnits { player: 1, ids: vec![marching], to: far, flags: 0 }),
    ]);
    for _ in 0..3 {
        g.step(&[]);
    }
    let fighting = soldier(&mut g, t, 34);
    g.unit_mut(fighting).unwrap().attack_until = g.tick + 1000;
    let post = g.post(t, &[]).unwrap();
    assert!(post.busy && post.better.iter().all(Vec::is_empty), "{post:?}");
    let before = g.mil.towers[&t].slots.clone();
    fill(&mut g, t);
    assert_eq!(g.mil.towers[&t].slots, before);
}

/// Looking changes nothing: the same match with and without somebody asking.
#[test]
fn asking_does_not_change_the_match() {
    let Some((mut g, t)) = tower() else { return };
    soldier(&mut g, t, 31);
    let mut other = g.clone();
    for _ in 0..200 {
        g.post(t, &[]);
        g.step(&[]);
        other.step(&[]);
    }
    assert_eq!(g.state_hash(), other.state_hash());
}

#[test]
fn the_last_one_leaves_only_for_one_of_the_other_kind() {
    let post = |inside: [Vec<Id>; 2], better: [Vec<Id>; 2], weak: [Vec<Id>; 2]| Post { room: [2, 2], inside, coming: 0, better, busy: false, weak };
    // swordsmen alone: the first one stays, the second may go
    let alone = post([vec![1, 2], vec![]], [vec![7, 8], vec![]], [vec![1, 2], vec![]]);
    assert_eq!(alone.next(true), Some(Next::Out { kind: 0, left: 1 }));
    // a bowman is near: he comes first
    let bow = post([vec![1, 2], vec![]], [vec![7, 8], vec![9]], [vec![1, 2], vec![]]);
    assert_eq!(bow.next(true), Some(Next::Call(vec![9])));
    // with him in it all swordsmen may go
    let both = post([vec![1, 2], vec![9]], [vec![7, 8], vec![]], [vec![1, 2], vec![]]);
    assert_eq!(both.next(true), Some(Next::Out { kind: 0, left: 0 }));
    // enemies about: nobody leaves
    assert_eq!(both.next(false), None);
}
