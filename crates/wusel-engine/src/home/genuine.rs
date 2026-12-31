// SPDX-License-Identifier: GPL-3.0-or-later

//! The files of Settlers IV are looked at beside the menu (`genuine.rs`), and whoever has changed them hears it once.

use super::Home;
use crate::{genuine, remembered, report, updater};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use wusel_match::GameId;
use wusel_menu::world::OddFiles;

/// Whoever wants to may play with changed files as long as this is tried out: in the versions 0.5.
const GO_ON: &str = "0.5.";

/// What [`remembered`] calls the state of the files that somebody has heard of.
const TOLD: &str = "odd_files_told";

/// The work beside the menu, and the folder it is about.
pub(super) struct Looking {
    folder: PathBuf,
    news: Receiver<Option<genuine::Odd>>,
    odd: Option<genuine::Odd>,
}

impl Home {
    /// Every frame. Begins when the copy that is read is another one.
    pub(super) fn look_at_files(&mut self) {
        let Some(folder) = self.menu.world.games.iter().find(|g| g.tag == wusel_menu::world::tag(GameId::S4)).and_then(|g| g.folder.clone()) else { return };
        if self.genuine.as_ref().is_none_or(|l| l.folder != folder) {
            self.menu.world.odd = None;
            let (tell, news) = channel();
            let root = folder.clone();
            _ = std::thread::Builder::new().name("genuine".into()).spawn(move || tell.send(genuine::look_at(&root)));
            self.genuine = Some(Looking { folder, news, odd: None });
            return;
        }
        let Some(Some(odd)) = self.genuine.as_ref().and_then(|l| l.news.try_recv().ok()) else { return };
        if odd.is_none() || remembered::get(TOLD) == odd.sum().as_str() {
            return;
        }
        let changed = odd.changed.iter().map(|c| c.0.clone()).collect();
        let may_go_on = updater::VERSION.starts_with(GO_ON);
        self.menu.world.odd = Some(OddFiles { folder: folder.display().to_string(), changed, missing: odd.missing.clone(), lacks: odd.lacks(), maps: odd.maps.clone(), may_go_on });
        self.genuine.iter_mut().for_each(|l| l.odd = Some(odd.clone()));
    }

    /// They have heard it, and hear it again when the files change. `goes_on`: they play with changed files, and the makers of
    /// the program are told which these are, as the button says.
    pub(super) fn odd_told(&mut self, goes_on: bool) {
        let Some(odd) = self.genuine.as_ref().and_then(|l| l.odd.as_ref()) else { return };
        remembered::set(TOLD, odd.sum().into());
        if goes_on && report::can_send() {
            let words = report::Words { text: format!("Plays Settlers IV with other files\n{}", odd.words()), ..report::Words::default() };
            if let Err(e) = report::queue::hand_in(&report::letter(&words, &[])) {
                log::warn!("the report about the files is not written: {e:#}");
            }
        }
    }
}
