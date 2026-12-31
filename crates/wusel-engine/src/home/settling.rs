// SPDX-License-Identifier: GPL-3.0-or-later

//! What the program does by itself while a game is set up (the page `landscape`): our own copy of the game ([`super::own`]), and
//! for Settlers IV the finer pictures of its community, from the site of their makers, who have allowed it and are named there.
//! The pictures go on being loaded during a match; after a restart both go on where they stopped, until they are there or
//! somebody has stopped them. Not on a phone: there the page has a button for the pictures, and the games stay where they are.

use super::{Home, folders, gather, sources::HD};
use crate::{hd, remembered};
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use wusel_library::{Error, Result, download, http::Client, known};
use wusel_match::{GameId, files};
use wusel_menu::world::{Fetch, Settles, tag};

/// In what is remembered: games whose menu was opened once, and what is still to come.
const SETTLED: &str = "settled";
const FINER: &str = "finer-wanted";
const COPIES: &str = "copies-wanted";
/// So much of the bar is for loading them; the rest is for unpacking.
const LOADED: f32 = 0.8;

/// The pictures are being loaded.
#[derive(Default)]
struct Loading {
    stop: download::Stop,
    done: AtomicU64,
    all: AtomicU64,
    end: OnceLock<Result<PathBuf>>,
}

/// It does not belong to the pages, which go when a match begins.
static LOADING: Mutex<Option<Arc<Loading>>> = Mutex::new(None);

fn loading() -> Option<Arc<Loading>> {
    LOADING.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn file() -> PathBuf {
    gather::library_folders().data.join("hd-patch.zip")
}

/// It is the file that the program has loaded.
pub(super) fn is_loaded(path: &std::path::Path) -> bool {
    path == file()
}

fn load(l: &Loading) -> Result<PathBuf> {
    let b = known::find(HD).and_then(|k| k.browser.as_ref()).ok_or(Error::Gone)?;
    let to = file();
    // (it was loaded before, and the program ended while it was unpacked)
    if to.is_file() {
        return Ok(to);
    }
    let url = b.address("wusel-engine")?;
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = to.with_extension("part");
    let watch = download::Watch {
        stop: &l.stop,
        progress: &|done, all| {
            l.done.store(done, Ordering::Relaxed);
            l.all.store(all, Ordering::Relaxed);
        },
    };
    let want = download::Want { url: &url, hosts: std::slice::from_ref(&b.host), bytes: b.bytes, sha256: "", repacked: true };
    download::load(&Client::new("wusel-engine"), want, &part, &watch)?;
    std::fs::rename(&part, &to)?;
    Ok(to)
}

/// Games (`s4`) that are here and whose menu nobody has opened yet. Whoever had the program before there was such a page has
/// seen the menus of all games that are here.
pub(super) fn unsettled() -> Vec<String> {
    let here: Vec<String> = GameId::ALL.into_iter().filter(|g| *g != GameId::Wl && files::folder(*g).is_some()).map(|g| tag(g).to_owned()).collect();
    if remembered::get(SETTLED).is_null() && crate::settings::first_launch_done() {
        remembered::set(SETTLED, json!(here));
    }
    let known = remembered::get(SETTLED);
    here.into_iter().filter(|t| !known.as_array().is_some_and(|all| all.iter().any(|k| k == t))).collect()
}

/// It is read from where nobody else changes it already: beside the program, as with an edition of one's own, or from a folder
/// that whoever starts the program has named. A copy of that would only take room.
fn stands_alone(game: GameId) -> bool {
    let named = match game {
        GameId::S4 => "WUSEL_DATA".to_owned(),
        g => format!("WUSEL_DATA_{}", tag(g).to_uppercase()),
    };
    let beside = |f: PathBuf| wusel_formats::home::program_folder().is_some_and(|p| f.starts_with(p));
    std::env::var_os(named).is_some_and(|v| !v.is_empty()) || files::folder(game).is_some_and(beside)
}

fn wanted(what: &str) -> Vec<String> {
    remembered::get(what).as_array().into_iter().flatten().filter_map(|t| t.as_str().map(String::from)).collect()
}

fn want(what: &str, tag: &str, on: bool) {
    let mut all = wanted(what);
    all.retain(|t| t != tag);
    if on {
        all.push(tag.into());
    }
    remembered::set(what, json!(all));
}

impl Home {
    /// Somebody opens the menu of this game for the first time.
    pub(super) fn settle(&mut self, game: GameId) {
        self.settling = Some(game);
        if folders::phone() {
            return;
        }
        if game == GameId::S4 && !hd::there().is_some() {
            self.fetch_finer(true);
        }
        self.fetch_copy(game, true);
    }

    pub(super) fn settled(&mut self, game: GameId) {
        want(SETTLED, tag(game), true);
        self.settling = None;
    }

    pub(super) fn fetch(&mut self, finer: bool, on: bool) {
        match self.settling {
            _ if finer => self.fetch_finer(on),
            Some(game) => self.fetch_copy(game, on),
            None => {}
        }
    }

    fn fetch_finer(&mut self, on: bool) {
        self.finer_failed = None;
        want(FINER, HD, on);
        match (on, loading()) {
            (true, None) => begin(),
            (false, Some(l)) => {
                l.stop.cancel();
                *LOADING.lock().unwrap_or_else(PoisonError::into_inner) = None;
            }
            (false, None) if self.awaits_finer() => self.stop_handing(),
            _ => {}
        }
    }

    fn fetch_copy(&mut self, game: GameId, on: bool) {
        want(COPIES, tag(game), on && self.menu.world.own_copies.is_some() && !super::own::has_copy(game) && !stands_alone(game));
        if on { self.go_on_copying() } else { self.own_step(wusel_menu::OwnStep::Stop) }
    }

    /// The next copy that is still to come, or the use of one that has come during a match.
    pub(super) fn go_on_copying(&mut self) {
        for t in wanted(COPIES) {
            let Some(game) = gather::game_of(&t) else { continue };
            if self.takes_copy(game) {
                want(COPIES, &t, false);
            } else if self.copy_one(game) {
                return;
            }
        }
    }

    /// Whatever became of the copy that was made: it is not tried again. (`stopped`: the program ends, or somebody wants it so.)
    pub(super) fn copied(&mut self, stopped: bool) {
        let now = self.menu.world.own_copies.as_ref().and_then(|c| c.now.as_ref()).map(|n| n.0.clone());
        if let Some(t) = now.filter(|_| !stopped) {
            want(COPIES, &t, false);
        }
    }

    /// The program begins, or a match is over.
    pub(super) fn resume_settling(&mut self) {
        if !wanted(FINER).is_empty() && loading().is_none() && !hd::there().is_some() && !folders::phone() {
            begin();
        }
        self.go_on_copying();
    }

    /// Every frame. True if the page has to be drawn again.
    pub(super) fn look_settling(&mut self) -> bool {
        if let Some(l) = loading()
            && let Some(end) = l.end.get()
        {
            *LOADING.lock().unwrap_or_else(PoisonError::into_inner) = None;
            match end {
                Ok(path) => self.set_up_loaded(HD, path.clone()),
                Err(Error::Stopped) => {}
                Err(e) => {
                    log::warn!("the HD graphics: {e}");
                    self.finer_failed = Some(super::library::why(e));
                }
            }
        }
        if hd::there().is_some() && !wanted(FINER).is_empty() && !self.awaits_finer() {
            want(FINER, HD, false);
            _ = std::fs::remove_file(file());
        }
        let now = self.settling.map(|game| Settles {
            finer: (game == GameId::S4).then(|| self.finer()),
            finer_bytes: known::find(HD).and_then(|k| k.browser.as_ref()).map_or(0, |b| b.bytes),
            copy: self.copy_of(game),
        });
        let changed = self.menu.world.settling != now;
        if changed {
            self.menu.settling(&mut self.ui, now);
        }
        changed
    }

    /// They cannot be set up. Without room for them the file stays, for another try; a broken one goes.
    pub(super) fn finer_failed(&mut self, e: &Error) {
        want(FINER, HD, false);
        if !matches!(e, Error::NoRoom { .. }) {
            _ = std::fs::remove_file(file());
        }
        self.finer_failed = Some(super::library::why(e));
    }

    fn finer(&self) -> Fetch {
        let rounded = |part: f32| Fetch::Coming((part * 100.0).round() / 100.0);
        if hd::there().is_some() {
            return Fetch::Here;
        }
        if let Some(l) = loading() {
            let (done, all) = (l.done.load(Ordering::Relaxed) as f32, l.all.load(Ordering::Relaxed).max(1) as f32);
            return rounded(done / all * LOADED);
        }
        match &self.finer_failed {
            _ if self.awaits_finer() => rounded(LOADED + (1.0 - LOADED) * self.shelf.library.handing().map_or(0.0, |h| h.1)),
            Some(why) => Fetch::Failed(why.clone()),
            None => Fetch::Away,
        }
    }

    fn awaits_finer(&self) -> bool {
        self.is_awaited(&file())
    }

    fn copy_of(&self, game: GameId) -> Option<Fetch> {
        let c = self.menu.world.own_copies.as_ref().filter(|_| !stands_alone(game))?;
        Some(match &c.now {
            _ if super::own::has_copy(game) => Fetch::Here,
            Some((t, part)) if t == tag(game) => Fetch::Coming(*part),
            _ => c.failed.clone().map_or(Fetch::Away, Fetch::Failed),
        })
    }
}

fn begin() {
    let l = Arc::new(Loading::default());
    *LOADING.lock().unwrap_or_else(PoisonError::into_inner) = Some(l.clone());
    let work = move || _ = l.end.set(load(&l));
    if let Err(e) = std::thread::Builder::new().name("finer pictures".into()).spawn(work) {
        log::error!("no thread for the HD graphics: {e}");
    }
}
