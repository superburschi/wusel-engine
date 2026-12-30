//! Whose files a match needs: every game it touches has to be installed, on every machine.
//!
//! A game is touched by its rules, by its map, by its tribes, also where another game has adopted
//! them, and by pictures that somebody's settlers have from it. It does not matter whether the
//! match could go on without its files: our own rules and drawings never stand in for a game that
//! is not there. [`Setup::problems`] asks for it before a match, the client's `owned` with
//! [`Match::touched`] wherever one comes from: a savegame, a recording, somebody else's room,
//! the command line.

use crate::setup::{Machine, Setup, Tribe};
use crate::{GameId, Match};

impl Tribe {
    /// The games it touches: the one whose rules it plays by, and the one where it is at home.
    pub fn touches(self) -> [GameId; 2] {
        [self.game, self.home().game]
    }
}

/// Each of them once, in the order of the series.
fn in_order(games: &[GameId]) -> Vec<GameId> {
    GameId::ALL.into_iter().filter(|g| games.contains(g)).collect()
}

impl Machine {
    /// Whether the game is installed there, whatever its release makes of the rules.
    pub fn has(&self, game: GameId) -> bool {
        self.games.contains(&game) || self.apart.contains(&game)
    }
}

impl Setup {
    /// All games this match touches. ([`Setup::games`]: those whose rules it has.)
    pub fn touched(&self) -> Vec<GameId> {
        let mut games = self.games();
        // (who only watches a recording has its games there, whatever the room says of a map)
        if self.show.is_none() {
            games.push(self.map.game);
        }
        for p in self.players().iter().filter_map(|&n| self.place(n)) {
            games.extend([p.tribe, p.guise].into_iter().flatten().flat_map(Tribe::touches));
        }
        in_order(&games)
    }

    /// Whether every machine can play this tribe and has the games it touches.
    pub fn everybody_has(&self, tribe: Tribe) -> bool {
        self.machines.iter().all(|m| m.games.contains(&tribe.game) && m.has(tribe.home().game))
    }
}

impl Match {
    /// All games this match touches. ([`Match::games`]: those whose rules it has.)
    pub fn touched(&self) -> Vec<GameId> {
        let mut games = self.games();
        for n in (1..=self.players()).filter(|n| self.plays(*n)) {
            games.extend([Some(self.tribe(n)), self.guise(n)].into_iter().flatten().flat_map(Tribe::touches));
        }
        // Widelands on a map of Settlers II, and Settlers IV on one of Settlers III
        games.extend(self.map_of());
        if self.s4().is_some_and(|g| g.steeper() != 0) {
            games.push(GameId::S3);
        }
        in_order(&games)
    }

    /// Whose map it is on, if another game's rules are chosen for it: Settlers II with the economy of
    /// Widelands. Such a match belongs to both.
    pub fn map_of(&self) -> Option<GameId> {
        (self.scenery().is_there() && !self.games().contains(&GameId::S2)).then_some(GameId::S2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::setup::{Device, Map, Problem, Wish};

    const S2: Tribe = Tribe { game: GameId::S2, number: 0 };
    const S3: Tribe = Tribe { game: GameId::S3, number: 1 };
    const S4: Tribe = Tribe { game: GameId::S4, number: 0 };
    const TROJANS: Tribe = Tribe { game: GameId::S4, number: 4 };
    /// The Egyptians as a full tribe of Settlers IV.
    const ADOPTED: Tribe = Tribe { game: GameId::S4, number: 5 };

    fn setup(game: GameId, have: &[GameId]) -> Setup {
        let mut s = Setup::new(Map { game, name: "Test".into(), checksum: 1 }, vec![None; 2], "Host", have.to_vec());
        s.apply(0, Wish::Join { local: 0, name: "P".into(), device: Device::Mouse });
        s
    }

    fn missing(s: &Setup) -> Vec<GameId> {
        let files = |p: Problem| if let Problem::Files { machine: 0, game } = p { Some(game) } else { None };
        s.problems().into_iter().filter_map(files).collect()
    }

    /// Whatever a match takes from another game: without it nobody plays.
    #[test]
    fn every_game_has_to_be_there() {
        use GameId::{S2 as II, S3 as III, S4 as IV, Wl};
        type Change = fn(&mut Setup);
        let cases: [(GameId, Change, &[GameId]); 8] = [
            (IV, |s| wish(s, S4, None), &[IV]),
            (IV, |s| wish(s, S2, None), &[II, IV]),
            (IV, |s| wish(s, S3, None), &[III, IV]),
            // only the pictures, or the people by the other game's rules
            (IV, |s| wish(s, TROJANS, Some(S3)), &[III, IV]),
            (IV, |s| wish(s, ADOPTED, None), &[III, IV]),
            // only the map
            (III, |s| wish(s, S4, None), &[III, IV]),
            (II, |s| assert!(s.set_rules(GameId::Wl)), &[II, Wl]),
            (II, |s| wish(s, S2, None), &[II]),
        ];
        for (map, change, touched) in cases {
            for lacks in GameId::ALL {
                let have: Vec<GameId> = GameId::ALL.into_iter().filter(|g| *g != lacks).collect();
                let mut s = setup(map, &have);
                s.set_options(vec![("more_tribes".into(), 1)]);
                change(&mut s);
                assert_eq!(s.touched(), touched, "{map:?}");
                let expected: Vec<GameId> = touched.iter().copied().filter(|g| *g == lacks).collect();
                assert_eq!(missing(&s), expected, "a map of {map:?} without {lacks:?}");
            }
        }
    }

    fn wish(s: &mut Setup, tribe: Tribe, guise: Option<Tribe>) {
        assert!(s.apply(0, Wish::Guise { local: 0, tribe: Some(tribe), guise }), "{tribe:?} {guise:?}");
    }

    /// Somebody who joins has to have them as well, but not in the release that plays by the
    /// same rules where only pictures come from it.
    #[test]
    fn everybody_has_to_have_them() {
        let mut s = setup(GameId::S4, &GameId::ALL);
        wish(&mut s, TROJANS, Some(S3));
        s.add_machine(5, "Other");
        s.apply(5, Wish::Files { games: vec![GameId::S4] });
        let files = Problem::Files { machine: 5, game: GameId::S3 };
        assert!(s.problems().contains(&files), "{:?}", s.problems());
        s.machines[1].apart = vec![GameId::S3];
        assert_eq!(s.problems(), [], "it is there");
        wish(&mut s, S3, None);
        assert!(s.problems().contains(&Problem::Release { machine: 5, game: Some(GameId::S3) }));
    }

    /// Chance gives nobody a tribe that somebody lacks, as long as there is another one.
    #[test]
    fn chance_stays_with_what_is_there() {
        let mut s = setup(GameId::S4, &[GameId::S4]);
        s.set_options(vec![("more_tribes".into(), 1)]);
        let all = s.tribes(1);
        assert!(all.contains(&ADOPTED) && all.contains(&S3));
        for seed in 0..200 {
            let mut s = s.clone();
            s.draw_tribes(&all, seed);
            assert_eq!(s.touched(), [GameId::S4], "{seed}: {:?}", s.place(1).unwrap().tribe);
        }
    }
}
