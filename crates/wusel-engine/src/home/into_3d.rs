// SPDX-License-Identifier: GPL-3.0-or-later

//! Somebody has chosen 3D among the graphics for Settlers I and II ([`crate::look_choice`]), and it is not switched on
//! yet: they are asked whether they want it. What it still needs is loaded while the match goes on, and then the land
//! is in 3D by itself.

use super::{library, over, sources};
use crate::table::Play;
use crate::{Running, options, solid};
use wusel_library::{Library, State};

/// The free trees and stones in the library, and how much that is to load.
const PACK: &str = "s2/own-models/wild";
const MEGABYTES: u32 = 42;

/// What it takes to see the land in 3D.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    /// Everything is here.
    Nothing,
    Pack,
    /// A game it is made of: its people and houses, or its ground.
    Game(&'static str),
}

impl Needs {
    /// `None`: it cannot be shown on this computer.
    fn now() -> Option<Needs> {
        match solid::lacks() {
            None => solid::offered().then_some(Needs::Nothing),
            Some(solid::FREE) => Some(Needs::Pack),
            Some(game) => Some(Needs::Game(game)),
        }
    }

    /// The game that has to come first, and the megabytes to load.
    pub(super) fn told(self) -> (Option<&'static str>, Option<u32>) {
        match self {
            Needs::Nothing => (None, None),
            Needs::Pack => (None, Some(MEGABYTES)),
            Needs::Game(game) => (Some(game), None),
        }
    }
}

/// The land can be seen in 3D on this computer, or could be with what is missing.
pub(crate) fn is_possible() -> bool {
    crate::simple::instead("view_3d").is_none() && Needs::now().is_some()
}

/// Somebody has chosen it, and something is missing for it, or it is switched off.
pub(crate) fn ask(r: &mut Running) {
    // (it is on its way already)
    if r.fetch.is_some() {
        return;
    }
    if let Some(needs) = Needs::now() {
        log::info!("the land in 3D needs {needs:?}");
        over::open(r, over::Goal::Solid(needs));
    }
}

/// The pages have closed over it.
pub(super) fn answered(r: &mut Running, yes: bool) {
    if !yes {
        return;
    }
    let needs = Needs::now();
    options::choose([("view_3d", 1)]);
    match needs {
        Some(Needs::Pack) => r.fetch = Some(Fetch { library: library::start(), asked: false }),
        _ => r.table.iter_mut().for_each(shown),
    }
}

fn shown(t: &mut Play) {
    t.loads = None;
    t.message(&tr!("look-now-3d"));
}

/// What is being loaded for it while the match goes on.
pub(crate) struct Fetch {
    library: Library,
    asked: bool,
}

/// How far it is.
enum Step {
    /// In percent.
    Loads(u32),
    Done,
    Failed(String),
}

impl Fetch {
    /// `None`: as before.
    fn step(&mut self) -> Option<Step> {
        if !self.asked {
            if !self.library.status().ready {
                return None;
            }
            self.asked = true;
            // (somebody may have switched it off, or their download stopped half-way)
            self.library.switch(solid::FREE, true);
            self.library.download(PACK);
        } else if !self.library.poll() {
            return None;
        }
        Some(match self.library.state(PACK) {
            State::Installed | State::Update | State::AlreadyThere(_) => Step::Done,
            State::Failed(e) => Step::Failed(library::why(&e)),
            State::Unknown | State::OnlyOnPage | State::Offline => Step::Failed(tr!("lib-gone")),
            State::Available | State::Waiting => Step::Loads(0),
            State::Loading { done, total } | State::Paused { done, total } => Step::Loads((done * 100 / total.max(1)) as u32),
            State::Unpacking { .. } | State::Checking => Step::Loads(100),
        })
    }
}

/// Before each frame of a match.
pub(super) fn look(r: &mut Running) {
    let (Some(fetch), Some(t)) = (r.fetch.as_mut(), r.table.as_mut()) else {
        r.fetch = None; // (the match has ended: what is here of it stays)
        return;
    };
    match fetch.step() {
        None => return,
        Some(Step::Loads(percent)) => return t.loads = Some(tr!("look-3d-loads", percent = percent)),
        Some(Step::Done) => {
            sources::know_packs(&fetch.library);
            // (it has changed what the match can show)
            options::choose([("view_3d", 1)]);
            shown(t);
        }
        Some(Step::Failed(why)) => {
            t.loads = None;
            t.message(&tr!("look-3d-not-loaded", why = why.as_str()));
        }
    }
    r.fetch = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// The question says how much it is, and the library knows it by this name.
    #[test]
    fn what_is_loaded() {
        let home = std::env::temp_dir().join(format!("wusel-into-3d-{}", std::process::id()));
        let library = Library::start(wusel_library::Config::new(&home));
        let since = Instant::now();
        while !library.status().ready && since.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(5));
        }
        let bytes = library.entry(PACK).and_then(|e| e.get).expect("the pack is in the list").bytes;
        assert_eq!((bytes as f64 / f64::from(1 << 20)).round() as u32, MEGABYTES);
        drop(library);
        _ = std::fs::remove_dir_all(home);
    }
}
