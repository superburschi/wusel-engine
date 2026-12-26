// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the music of Settlers I to III is read: in the copy in use, or in another one that has
//! more of it. The menu and the matches ask here, so that both play the same.

use std::path::{Path, PathBuf};
use wusel_match::{GameId, lends};
use wusel_sound::{
    Game,
    music::{self, People, Piece},
    speaker::Speaker,
};

/// The folders that may have it, the best one first.
fn places(id: GameId, used: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = lends::music(id).into_iter().collect();
    if !all.iter().any(|f| f == used) {
        all.push(used.into());
    }
    all
}

/// The first of these folders in which there is music, and its pieces.
pub fn best(id: GameId, game: Game, used: &Path, people: Option<People>) -> Option<(PathBuf, Vec<Piece>)> {
    let read = |from: PathBuf| {
        let pieces = music::pieces(game, &from, people, Default::default(), Default::default());
        (!pieces.is_empty()).then_some((from, pieces))
    };
    places(id, used).into_iter().find_map(read)
}

/// Tells the speaker where the music is, and gives the names of its pieces.
pub fn give(speaker: &mut Speaker, id: GameId, game: Game, used: &Path) -> Vec<String> {
    let Some((from, pieces)) = best(id, game, used, None) else { return Vec::new() };
    speaker.music_from(game, &from);
    pieces.iter().map(Piece::name).collect()
}
