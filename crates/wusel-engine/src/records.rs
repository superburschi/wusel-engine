// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the music of Settlers I to III is read: in the copy in use, in another one that has more
//! of it, or in what the player has added on the page "Games and add-ons". The menu and the matches ask here, so that both play the same.

use crate::options;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use wusel_library::recognise;
use wusel_match::{GameId, files, lends};
use wusel_sound::{
    Game,
    music::{self, Instruments, Piece, Source},
    soundfont,
    speaker::{Settings as Levels, Speaker},
};

/// For Settlers II, added by the player: the newest one first.
static OWN: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

pub fn use_own(folders: Vec<PathBuf>) {
    *OWN.lock().unwrap_or_else(PoisonError::into_inner) = folders;
}

fn own(id: GameId) -> Vec<PathBuf> {
    if id == GameId::S2 { OWN.lock().unwrap_or_else(PoisonError::into_inner).clone() } else { Vec::new() }
}

/// The player's SoundFont: its number for [`Instruments::Added`].
static FONT: Mutex<Option<u32>> = Mutex::new(None);

/// `folders`: those that have one, the newest first.
pub fn use_instruments(folders: Vec<PathBuf>) {
    let font = |f: &PathBuf| {
        let files = std::fs::read_dir(f).into_iter().flatten().flatten().map(|e| e.path());
        files.filter(|p| recognise::is_font(&p.to_string_lossy()) && p.is_file()).min()
    };
    let number = folders.iter().find_map(font).map(|p| soundfont::add(&p));
    *FONT.lock().unwrap_or_else(PoisonError::into_inner) = number;
}

/// Where it is looked for first; another answer means that there may be other music now.
pub fn place(id: GameId) -> Option<PathBuf> {
    own(id).into_iter().next().or_else(|| lends::music(id))
}

/// What the option `s2_music` says.
fn chosen() -> (Source, Instruments) {
    let font = *FONT.lock().unwrap_or_else(PoisonError::into_inner);
    let instruments = font.map_or(Instruments::Auto, Instruments::Added);
    match options::value("s2_music") {
        1 => (Source::Midi, instruments),
        2 => (Source::Midi, Instruments::Card),
        _ => (Source::Auto, instruments),
    }
}

/// The volumes with it.
pub fn levels(now: Levels) -> Levels {
    let (source, instruments) = chosen();
    Levels { source, instruments, ..now }
}

/// The folders that may have it, the best one first.
fn places(id: GameId, used: &Path) -> Vec<PathBuf> {
    let mut all = own(id);
    all.extend(lends::music(id));
    if !all.iter().any(|f| f == used) {
        all.push(used.into());
    }
    match chosen() {
        // (the settings for such a card are not in every edition)
        (_, Instruments::Card) => all.sort_by_key(|f| music::card(f).is_none()),
        (Source::Midi, _) => all.sort_by_key(|f| f != used),
        _ => {}
    }
    all
}

/// Tells the speaker where the music is, and gives the names of its pieces.
pub fn give(speaker: &mut Speaker, id: GameId, game: Game, used: &Path) -> Vec<String> {
    let (source, instruments) = chosen();
    let read = |from: PathBuf| {
        let pieces = music::pieces(game, &from, None, source, instruments);
        (!pieces.is_empty()).then_some((from, pieces))
    };
    let Some((from, pieces)) = places(id, used).into_iter().find_map(read) else { return Vec::new() };
    speaker.music_from(game, &from);
    pieces.iter().map(Piece::name).collect()
}

/// Other volumes, or other music: then the names of the new pieces.
pub fn adjust(speaker: &mut Speaker, id: GameId, game: Game, to: Levels) -> Option<Vec<String>> {
    let now = speaker.settings();
    if now == to {
        return None;
    }
    let other = (now.source, now.instruments) != (to.source, to.instruments);
    let names = files::folder(id).filter(|_| other).map(|used| give(speaker, id, game, &used));
    speaker.set_settings(to);
    names
}
