//! Civilians on land that is not their player's (`flight.rs`): they walk home, wander about if there
//! is no home near enough, and are gone after four walks. Measured in the original.

use wusel_formats::{install, map::MapFile};
use wusel_game::entity::{Entity, Kind};
use wusel_game::game::Game;
use wusel_game::grid::{Pos, Spiral};
use wusel_game::world::flag;
use std::sync::Arc;

const CARRIER: u16 = 1;
const WOODCUTTER: u16 = 5;

fn game() -> Option<Game> {
    let d = install::find()?;
    let map = MapFile::open(&d.join("Map/Multiplayer/4 Isles.map")).ok()?;
    Some(Game::from_map(&map, Arc::new(wusel_game::rules::Rules::load(&d, false).unwrap())).unwrap())
}

fn run(g: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        g.step(&[]);
    }
}

/// The nearest free ground to the start of a player that nobody owns, somewhat away from every border.
fn wild(g: &Game, player: u8) -> Pos {
    let start = g.players[usize::from(player) - 1].start;
    let nobodys = |c: Pos| Spiral::get().up_to(6).iter().all(|s| g.world.owner_at(c.offset(s.dx.into(), s.dy.into())) == 0);
    let free = |c: Pos| {
        let i = g.world.idx(c);
        g.world.map_obj[i] == 0 && g.world.flags[i] & (flag::BLOCKED | flag::BUILDING) == 0
    };
    let mut cells = Spiral::get().entries.iter().map(|s| start.offset(s.dx.into(), s.dy.into()));
    cells.find(|&c| g.world.inside(c) && free(c) && nobodys(c)).unwrap()
}

/// Somebody new at that place, put there by the script.
fn put(g: &mut Game, player: u8, kind: u16, at: Pos) -> (u32, u32) {
    let known: Vec<u32> = g.entities.iter().map(|e| e.uid).collect();
    g.run_line(1, &format!("Settlers.AddSettlers({}, {}, {player}, {kind}, 1)", at.x, at.y));
    let new = |e: &&Entity| e.alive && !known.contains(&e.uid) && matches!(&e.kind, Kind::Settler(s) if s.stype == kind);
    let e = g.entities.iter().find(new).unwrap();
    (e.id, e.uid)
}

fn place(g: &Game, (id, uid): (u32, u32)) -> Option<Pos> {
    g.entities.get(id).filter(|e| e.alive && e.uid == uid).map(|e| e.pos)
}

#[test]
fn carriers_go_home_from_foreign_land() {
    let Some(mut g) = game() else { return };
    run(&mut g, 20);
    let at = wild(&g, 1);
    let man = put(&mut g, 1, CARRIER, at);
    let first = (0..900).find_map(|_| {
        g.step(&[]);
        let p = place(&g, man).expect("he lost his way");
        (g.world.owner_at(p) == 1).then_some(p)
    });
    let first = first.expect("he never came home");
    // (there he is one of the idle ones: he steps apart, no more)
    run(&mut g, 200);
    let now = place(&g, man);
    assert!(now.is_none_or(|p| g.world.owner_at(p) == 1), "from {first:?} to {now:?}");
}

#[test]
fn without_a_home_they_are_gone_after_four_walks() {
    let Some(mut g) = game() else { return };
    run(&mut g, 20);
    // (another island: no way home)
    let at = wild(&g, 2);
    let man = put(&mut g, 1, CARRIER, at);
    let (mut ticks, mut far) = (0, 0);
    while let Some(p) = place(&g, man) {
        far = far.max(p.dist(at));
        g.step(&[]);
        ticks += 1;
        assert!(ticks < 500, "still there, at {p:?}");
    }
    assert!(ticks > 30 && far > 0, "gone after {ticks} ticks, at most {far} cells away");
}

/// Prisoners of a mission, for example.
#[test]
fn whoever_a_script_puts_there_stays_unless_he_is_a_carrier() {
    let Some(mut g) = game() else { return };
    run(&mut g, 20);
    let at = wild(&g, 2);
    let man = put(&mut g, 1, WOODCUTTER, at);
    run(&mut g, 700);
    assert_eq!(place(&g, man), Some(at));
    // as soon as somebody takes the land he has to go
    for s in Spiral::get().up_to(12) {
        let c = at.offset(s.dx.into(), s.dy.into());
        if g.world.inside(c) {
            let i = g.world.idx(c);
            g.world.owner[i] = 2;
        }
    }
    run(&mut g, 500);
    assert_eq!(place(&g, man), None);
}
