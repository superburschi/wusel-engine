// SPDX-License-Identifier: GPL-3.0-or-later

//! The cheats of the originals: only where the match allows them, the same for everybody who
//! follows the orders, and kept in savegames.

use wusel_match::cheats::Trick;
use wusel_match::{GameId, Match, Order, Rulebook, files};
use wusel_s2::{State, data::Nation, geometry::{Pt, Size}, ground::{Land, S2Ground, Surface}, settings::{PlayerSetup, Settings}};

fn s2() -> Match {
    let land = S2Ground::flat(Size::new(96, 96), Surface::MEADOW);
    let players = [Nation::Romans, Nation::Vikings].map(PlayerSetup::human);
    let mut state = State::new(Land::S2(land), &players, Settings::default()).unwrap();
    state.start(&[Some(Pt::new(16, 16)), Some(Pt::new(48, 48))]).unwrap();
    state.into()
}

fn order(player: u8, trick: Trick) -> (u8, Order) {
    (player, Order::Cheat(trick))
}

fn headquarters(m: &Match, player: u8) -> usize {
    let g = m.s2().unwrap();
    let at = Pt::new(80, 80);
    usize::from(g.world.owner(at) == player)
}

const FAR: Trick = Trick::Headquarters { at: [80, 80] };

#[test]
fn nothing_happens_where_they_are_not_allowed() {
    let (mut quiet, mut m) = (s2(), s2());
    for t in 0..40 {
        quiet.step(&[]);
        m.step(&if t % 10 == 5 { vec![order(1, Trick::Switch(true)), order(1, Trick::Sight(true)), order(1, FAR)] } else { vec![] });
    }
    assert_eq!(quiet.state_hash(), m.state_hash());
    assert!(!m.cheats().used() && !m.cheats().on(1) && !m.cheats().sees_all(1));
}

#[test]
fn alone_they_work_once_they_are_on() {
    let mut m = s2();
    m.play_alone(true);
    m.step(&[order(1, FAR), order(1, Trick::Sight(true))]);
    assert_eq!((headquarters(&m, 1), m.cheats().sees_all(1), m.cheats().used()), (0, false, false), "they were not on");
    m.step(&[order(1, Trick::Switch(true))]);
    m.step(&[order(1, FAR), order(1, Trick::Sight(true)), order(2, Trick::Sight(true))]);
    assert_eq!((headquarters(&m, 1), m.cheats().sees_all(1), m.cheats().sees_all(2)), (1, true, false));
    // nobody (the game itself) has no cheats, and there is no third player
    m.step(&[order(0, Trick::Switch(true)), order(3, Trick::Switch(true))]);
    assert!(!m.cheats().on(3));

    // somebody who does the same has the same
    let mut again = s2();
    again.play_alone(true);
    again.step(&[]);
    let without = again.state_hash();
    again.step(&[order(1, Trick::Switch(true))]);
    again.step(&[order(1, FAR), order(1, Trick::Sight(true))]);
    again.step(&[]);
    assert_eq!(again.state_hash(), m.state_hash());
    assert_ne!(again.state_hash(), without);

    // switched off, nothing can be done, but the match remembers
    m.step(&[order(1, Trick::Switch(false))]);
    m.step(&[order(1, Trick::Headquarters { at: [16, 80] })]);
    assert_eq!(m.s2().unwrap().world.owner(Pt::new(16, 80)), 0);
    assert!(m.cheats().used() && !m.cheats().on(1));
}

/// The debug view shows somebody else's things: that is noted wherever cheats are allowed, and
/// does nothing else.
#[test]
fn looking_at_others_is_noted() {
    let look = || vec![order(1, Trick::Look)];
    let (mut quiet, mut m) = (s2(), s2());
    quiet.step(&[]);
    m.step(&look());
    assert_eq!((m.state_hash(), m.cheats().used()), (quiet.state_hash(), false), "nobody has agreed on it");
    m.agree_on_cheats(true);
    m.step(&look());
    assert_eq!((m.cheats().used(), m.cheats().on(1), m.cheats().sees_all(1)), (true, false, false));
    quiet.step(&[]);
    assert_eq!(m.s2().unwrap().hash(), quiet.s2().unwrap().hash());
    let mut alone = s2();
    alone.play_alone(true);
    alone.step(&look());
    assert!(alone.cheats().used());
}

/// Whoever has the debug view is known for it in everything there is of the match; where nobody has
/// agreed on it, there is nothing to know.
#[test]
fn the_debug_view_stays_with_a_name() {
    let mut m = s2();
    m.step(&[order(1, Trick::DebugView)]);
    assert!(!m.cheats().has_debug_view(1) && !m.cheats().used());
    m.agree_on_cheats(true);
    m.step(&[order(2, Trick::DebugView)]);
    assert_eq!([1, 2].map(|p| m.cheats().has_debug_view(p)), [false, true]);
    assert!(m.cheats().used() && !m.cheats().on(2) && !m.cheats().sees_all(2));
    let mut b = Match::from_bytes(&m.to_bytes(), &Rulebook::default()).unwrap();
    assert_eq!(b.state_hash(), m.state_hash());
    // also when somebody goes on with it alone, or without cheats
    b.play_alone(true);
    b.agree_on_cheats(false);
    assert!(b.cheats().has_debug_view(2) && b.cheats().used());
}

#[test]
fn somebody_wins_at_once() {
    let mut m = s2();
    m.play_alone(true);
    m.step(&[order(1, Trick::Win)]);
    assert!(!m.won(1), "they were not on");
    m.step(&[order(1, Trick::Switch(true))]);
    m.step(&[order(1, Trick::Win)]);
    assert!(m.won(1) && !m.won(2));
    m.step(&[order(2, Trick::Switch(true))]);
    m.step(&[order(2, Trick::Win)]);
    assert!(!m.won(2), "it is decided already");
}

#[test]
fn savegames_keep_them() {
    let mut m = s2();
    m.play_alone(true);
    m.step(&[order(1, Trick::Switch(true))]);
    m.step(&[order(1, Trick::Sight(true))]);
    let mut b = Match::from_bytes(&m.to_bytes(), &Rulebook::default()).unwrap();
    assert_eq!((b.cheats(), b.state_hash()), (m.cheats(), m.state_hash()));
    for m in [&mut m, &mut b] {
        m.step(&[order(1, FAR)]);
        assert_eq!(headquarters(m, 1), 1);
    }
    assert_eq!(b.state_hash(), m.state_hash());

    // it goes on over the network: they are over, but it still does not count
    b.play_alone(false);
    let before = b.s2().unwrap().hash();
    b.step(&[order(1, Trick::Switch(true)), order(1, Trick::Sight(true))]);
    assert!(b.cheats().used() && !b.cheats().on(1) && !b.cheats().sees_all(1));
    assert_ne!(before, 0);

    // the rules of the match stay with it, too
    let mut c = s2();
    c.agree_on_cheats(true);
    let mut c = Match::from_bytes(&c.to_bytes(), &Rulebook::default()).unwrap();
    c.play_alone(false);
    c.step(&[order(2, Trick::Switch(true))]);
    assert!(c.cheats().is_rule() && c.cheats().on(2) && !c.cheats().on(1));
}

/// Settlers IV (with the installed game only): a line for the script, and the end.
#[test]
fn lines_and_victory() {
    use wusel_formats::map::MapFile;
    use wusel_game::{game::Game, rules::Rules};
    let Some(dir) = files::folder(GameId::S4) else { return };
    let rules = std::sync::Arc::new(Rules::load(&dir, true).unwrap());
    let map = MapFile::open(&dir.join("Map/Multiplayer/SixPack.map")).unwrap();
    let mut m: Match = Game::from_map(&map, rules).unwrap().into();
    m.play_alone(true);
    for _ in 0..20 {
        m.step(&[]);
    }
    let at = {
        let g = m.s4().unwrap();
        g.entities.iter().find(|e| e.alive && e.owner == 1).unwrap().pos
    };
    let line = format!("Settlers.AddSettlers({}, {}, 1, 1, 7)", at.x, at.y);
    let count = |m: &Match| m.s4().unwrap().entities.iter().filter(|e| e.alive && e.owner == 1).count();
    let before = count(&m);
    m.step(&[order(1, Trick::Script(line.clone()))]);
    assert_eq!(count(&m), before, "they were not on");
    m.step(&[order(1, Trick::Switch(true))]);
    m.step(&[order(1, Trick::Script(line))]);
    assert_eq!(count(&m), before + 7);
    // a mistake and a line without an end harm nobody
    m.step(&[order(1, Trick::Script("Settlers.(".into())), order(1, Trick::Script("while 1 do end".into()))]);
    m.step(&[order(1, Trick::Win)]);
    for _ in 0..40 {
        m.step(&[]);
    }
    assert!(m.s4().unwrap().mil.winner.is_some(), "nobody has won");
}

/// Goods and people come at once, and only while the cheats are on.
#[test]
fn something_for_nothing() {
    use wusel_match::ai::Cheat;
    use wusel_match::chronicle::Number;
    let mut m = s2();
    m.play_alone(true);
    let soldiers = |m: &Match, p: usize| m.samples()[p - 1][Number::Soldiers as usize];
    let before = [1, 2].map(|p| soldiers(&m, p));
    m.step(&[order(1, Trick::Gift(Cheat::Soldiers))]);
    assert_eq!([1, 2].map(|p| soldiers(&m, p)), before, "they were not on");
    m.step(&[order(1, Trick::Switch(true)), order(1, Trick::Gift(Cheat::Soldiers))]);
    assert_eq!([1, 2].map(|p| soldiers(&m, p)), [before[0] + 20, before[1]]);
}

/// With others: only if everybody agrees, and in the same tick on every machine. Who comes later has
/// agreed on nothing.
#[test]
fn everybody_has_to_agree() {
    let (yes, no) = (Trick::Agree(true), Trick::Agree(false));
    // (there has to be a computer player who can take a seat)
    wusel_mind::play::install();
    let mut m = s2();
    m.play_alone(false);
    // nobody has asked
    m.step(&[order(1, yes.clone()), order(2, yes.clone()), order(1, Trick::Switch(true))]);
    assert!(!m.cheats().allowed() && !m.cheats().used() && m.asked_for_cheats().is_none());
    // a no ends it, and so does no answer
    m.step(&[order(1, Trick::Ask)]);
    let asked = m.asked_for_cheats().unwrap();
    assert_eq!((asked.by, asked.people), (1, vec![(1, true), (2, false)]));
    assert!(!m.may_ask_for_cheats(2) && !m.cheats().allowed());
    m.step(&[order(2, no)]);
    assert!(m.asked_for_cheats().is_none() && !m.cheats().allowed());
    // whoever was refused has to wait, also in a savegame; the others can ask
    let second = m.beat().per_second();
    assert_eq!([1, 2].map(|p| (m.may_ask_for_cheats(p), m.cheats_pause(p))), [(false, Some(wusel_match::accord::PAUSE)), (true, None)]);
    let refused = m.tick();
    m.step(&[order(1, Trick::Ask)]);
    assert!(m.asked_for_cheats().is_none());
    let mut m = Match::from_bytes(&m.to_bytes(), &Rulebook::default()).unwrap();
    assert!(!m.may_ask_for_cheats(1));
    m.step(&[order(2, Trick::Ask)]);
    let ticks = wusel_match::accord::SECONDS * second;
    (0..ticks).for_each(|_| m.step(&[]));
    assert!(m.asked_for_cheats().is_none() && !m.cheats().allowed());
    m.step(&[order(1, yes.clone())]);
    assert!(!m.cheats().allowed(), "too late");
    assert!(!m.may_ask_for_cheats(2), "no answer is a no");
    while !m.may_ask_for_cheats(1) {
        m.step(&[]);
    }
    assert_eq!(m.tick() - refused, wusel_match::accord::PAUSE * second);
    // somebody who is asked while it is saved can still answer
    m.step(&[order(1, Trick::Ask)]);
    let mut b = Match::from_bytes(&m.to_bytes(), &Rulebook::default()).unwrap();
    for m in [&mut m, &mut b] {
        assert!(m.asked_for_cheats().is_some());
        m.step(&[order(2, yes.clone())]);
        assert!(m.cheats().is_rule() && m.cheats_by_accord() && !m.cheats().used());
        m.step(&[order(2, Trick::Switch(true))]);
        assert!(m.cheats().on(2) && m.cheats().used());
    }
    assert_eq!(b.state_hash(), m.state_hash());
    // a computer player takes the seat, and then somebody else: they have not said anything
    let seat = |computer| (0, wusel_match::Order::Computer { player: 1, computer });
    let ai = wusel_match::ai::stand_in(m.tribe(1));
    m.step(&[seat(ai)]);
    assert!(m.cheats().on(2), "who has left does not count");
    m.step(&[seat(None)]);
    assert!(!m.cheats().allowed() && !m.cheats().on(2) && m.cheats().used());
    assert!(m.may_ask_for_cheats(1));
}
