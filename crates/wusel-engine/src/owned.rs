//! Every game that a match takes something from has to be installed here, whichever way the match
//! comes in: from the pages, a savegame, a recording, somebody else's room or the command line.
//! ([`Match::touched`] says which games those are. The lobby asks for them before a match, too.)

use crate::session::Session;
use crate::tr;
use anyhow::Result;
use wusel_match::{GameId, Match};

/// The files of these games are missing, ready to read.
fn words(missing: &[GameId]) -> String {
    let games: Vec<&str> = missing.iter().map(|g| g.title()).collect();
    tr!("match-needs-games", games = games.join(", ").as_str())
}

/// Whether this match may be played or shown here.
pub fn check(m: &Match) -> Result<()> {
    let missing = m.missing();
    anyhow::ensure!(missing.is_empty(), "{}", words(&missing));
    Ok(())
}

/// The same for a match that is about to begin. (A guest may still wait for it.)
pub fn check_session(s: &Session) -> Result<()> {
    match s {
        Session::Guest(g) => g.game.as_ref().map_or(Ok(()), |m| check(m)),
        _ => check(s.running()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_missing_games_are_named() {
        let text = words(&[GameId::S2, GameId::S4]);
        assert!(text.contains("The Settlers II, The Settlers IV"), "{text}");
    }
}
