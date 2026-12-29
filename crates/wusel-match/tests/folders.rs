// SPDX-License-Identifier: GPL-3.0-or-later

//! Every game that is here is taken for itself alone. The games may lie side by side in one folder,
//! and the search of Settlers IV once took the folder of Settlers III, which has the same names.

use std::path::PathBuf;
use wusel_formats::install;
use wusel_match::{GameId, files};

const PLAYED: [GameId; 4] = [GameId::S1, GameId::S2, GameId::S3, GameId::S4];

/// The only test in this file: it chooses the folder of Settlers IV for the whole program.
#[test]
fn a_game_is_never_taken_for_another() {
    let all: Vec<(GameId, PathBuf)> = PLAYED.into_iter().flat_map(|g| files::folders(g).into_iter().map(move |f| (g, f))).collect();
    if all.is_empty() {
        println!("skipped: no game is here");
    }
    for (game, folder) in all {
        let as_what: Vec<GameId> = PLAYED.into_iter().filter(|g| g.is_in(&folder)).collect();
        assert_eq!(as_what, [game], "{}", folder.display());
        install::choose(Some(folder.clone()));
        let taken = install::find().is_some_and(|f| f == folder);
        assert_eq!(taken, game == GameId::S4, "the search of Settlers IV and {}", folder.display());
    }
}
