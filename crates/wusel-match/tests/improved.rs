// SPDX-License-Identifier: GPL-3.0-or-later

//! What the lobby says about who plays better than they used to ([`Setup::plays_improved`]) is what the match then does.
//! Needs the files of Settlers IV.

use wusel_match::ai::{Computer, S4_CLASSIC, S4_OWN};
use wusel_match::setup::{MapData, Setup, Tribe};
use wusel_match::{GameId, Rulebook, files};

#[test]
fn the_lobby_knows_who_plays_better() {
    let Some(folder) = files::folder(GameId::S4) else { return };
    wusel_mind::play::install();
    let book: Rulebook = std::sync::Arc::new(wusel_game::rules::Rules::load(&folder, false).unwrap()).into();
    let path = std::path::Path::new("RD_JSHKFBH0.s4world");
    let map = MapData::open(GameId::S4, path).unwrap();
    // Romans, Vikings, Mayans, Trojans
    let tribes = [0, 1, 2, 4];
    let mut said = Vec::new();
    for (ai, level, goods, sturdy) in [(S4_OWN, 3, 3, 1), (S4_OWN, 2, 3, 1), (S4_OWN, 1, 3, 1), (S4_OWN, 3, 1, 1), (S4_OWN, 3, 3, 0), (S4_CLASSIC, 1, 3, 1)] {
        let mut s = Setup::for_map(&map, "RD_JSHKFBH0", "Host", vec![GameId::S4]).unwrap();
        s.goods = goods;
        s.options = vec![("sturdy_computers".into(), sturdy)];
        for (n, number) in (1..).zip(tribes) {
            assert!(s.set_computer(n, Some(Computer::new(ai, level))));
            assert!(s.set_tribe(n, Some(Tribe { game: GameId::S4, number })));
        }
        let m = s.begin(&map, Some(path), &book, 7).unwrap();
        let g = m.s4().unwrap();
        let does = |n: u8| {
            let own = m.computer(n).unwrap();
            let plain = g.ai.players[usize::from(n) - 1].plain && own.level > 2 && own.ai == S4_OWN;
            plain || own.ai == "layers" || own.ai.starts_with("plan-")
        };
        let says = |n: u8| s.plays_improved(&Computer::new(ai, level), s.place(n).unwrap().tribe.unwrap());
        let [says, does] = [(1..=4).map(says).collect::<Vec<_>>(), (1..=4).map(does).collect()];
        assert_eq!(says, does, "{ai} {level}, goods {goods}, sturdy {sturdy}");
        said.push(says);
    }
    assert_eq!(said[0], [true, false, true, true], "not the Vikings");
    assert_eq!(said[4], said[0], "the hard one is ours, whatever the rules say of the others");
    // (easy and normal are as in the original)
    assert!(said[1].iter().chain(&said[2]).chain(&said[5]).all(|x| !x));
}
