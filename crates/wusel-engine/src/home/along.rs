// SPDX-License-Identifier: GPL-3.0-or-later

//! What comes along with a new program (the page `setup`): the player's settings and savegames from before, or a new beginning
//! beside them. Nothing is ever deleted here: what is not wanted any more is put aside ([`crate::whereabouts::OLD`]). The games
//! are copied when their menus open for the first time ([`super::settling`]).

use super::beside;
use crate::{edition, setup, whereabouts};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use wusel_formats::home;
use wusel_menu::world::{Installing, Older};
use wusel_setup::{Trouble, Wish};

/// What the page asks about, looked up beside it.
pub(super) struct Found(Option<Older>);

impl Found {
    pub(super) fn show(self, s: &mut Installing) {
        s.before = self.0;
    }
}

/// Tells twice: at once what there is, and then how large it is. `folder`: for the program.
pub(super) fn look(folder: &Path, tell: &Sender<Found>) {
    let usual = home::usual();
    // (a program that goes into the old folder itself cannot begin afresh beside it)
    let there = whereabouts::is_data(&usual) && !whereabouts::holds(&usual, folder);
    for whole in [false, true] {
        let bytes = if whole && there { of_the_player(&usual) } else { 0 };
        _ = tell.send(Found(there.then(|| Older { bytes, folder: usual.display().to_string() })));
    }
}

/// Without the games, and what is made again by itself.
fn of_the_player(data: &Path) -> u64 {
    let parts = std::fs::read_dir(data).into_iter().flatten().flatten().filter(|e| !e.file_name().to_str().is_some_and(|n| beside::LEFT_OUT.contains(&n)));
    parts.map(|e| if e.path().is_dir() { whereabouts::size(&e.path()) } else { e.metadata().map_or(0, |m| m.len()) }).sum()
}

/// Whether nothing stands in the way of putting this aside. Asked before anything is changed.
pub(super) fn free(data: &Path) -> Result<(), Trouble> {
    edition::free_to_change(data)
}

/// The settings and savegames in `data` go into a folder beside it. Copies of games stay.
pub(super) fn put_aside(data: &Path, day: &str) -> Result<PathBuf, Trouble> {
    free(data)?;
    let top = data.parent().ok_or_else(|| Error::from(ErrorKind::NotFound))?;
    let name = |n: u32| top.join(if n == 1 { format!("{}{day}", whereabouts::OLD) } else { format!("{}{day}-{n}", whereabouts::OLD) });
    let place = (1..100).map(name).find(|p| !p.exists()).ok_or_else(|| Error::from(ErrorKind::AlreadyExists))?;
    wusel_files::rename(data, &place)?;
    if place.join("games").is_dir() {
        std::fs::create_dir_all(data)?;
        wusel_files::rename(&place.join("games"), &data.join("games"))?;
    }
    for cache in whereabouts::CACHES {
        _ = std::fs::remove_dir_all(place.join(cache));
    }
    log::info!("{} is in {} now", data.display(), place.display());
    Ok(place)
}

/// The program is there: now what somebody has chosen to go with it. `keeps`: the settings from before. Where the older ones
/// are now, if they were put aside.
pub(super) fn bring(wish: &Wish, keeps: bool, hands: &Hands) -> Result<Option<PathBuf>, Trouble> {
    let data = setup::data_of(wish);
    let keeps = keeps || whereabouts::holds(&data, &wish.folder);
    let aside = if !keeps && whereabouts::is_data(&data) { Some(put_aside(&data, &crate::dates::day_at(crate::replay::unix_now()).to_string())?) } else { None };
    std::fs::create_dir_all(&data)?;
    hands.on();
    Ok(aside)
}

/// Gives the installed program what was chosen here: at once, and again when this one ends.
#[derive(Clone)]
pub(super) struct Hands {
    pub(super) data: PathBuf,
    /// It begins afresh: of the settings from before it only gets where the games are.
    pub(super) afresh: bool,
}

impl Hands {
    pub(super) fn on(&self) {
        setup::hand_on(&self.data, self.afresh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::updater;

    #[test]
    fn afresh_deletes_nothing() {
        let top = std::env::temp_dir().join(format!("wusel-afresh-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&top);
        let data = top.join("wusel-engine");
        let put = |name: &str| {
            std::fs::create_dir_all(data.join(name).parent().unwrap()).unwrap();
            std::fs::write(data.join(name), name).unwrap();
        };
        let all = |f: &Path| {
            let mut all: Vec<String> = updater::walk(f).iter().map(|p| p.strip_prefix(f).unwrap().display().to_string().replace('\\', "/")).collect();
            all.sort();
            all
        };
        for f in ["settings.cfg", "saves/a.s4save", "library/s4/a.map", "cache/big", "games/The Settlers II/DATA/a"] {
            put(f);
        }
        let old = put_aside(&data, "2026-12-26").unwrap();
        assert_eq!(old, top.join("wusel-engine-old-2026-12-26"));
        assert_eq!(all(&old), ["library/s4/a.map", "saves/a.s4save", "settings.cfg"]);
        // copies of games are no memories
        assert_eq!(all(&data), ["games/The Settlers II/DATA/a"]);
        put("settings.cfg");
        assert_eq!(put_aside(&data, "2026-12-26").unwrap(), top.join("wusel-engine-old-2026-12-26-2"));
        // nobody's settings are taken away from a program that runs
        put("settings.cfg");
        let turn = data.join("running/1");
        std::fs::create_dir_all(turn.parent().unwrap()).unwrap();
        let held = home::lock(&turn);
        assert!(matches!(held, home::Lock::Ours(_)) && matches!(put_aside(&data, "2026-12-26"), Err(Trouble::Running)));
        drop(held);
        std::fs::remove_dir_all(&top).unwrap();
    }
}
