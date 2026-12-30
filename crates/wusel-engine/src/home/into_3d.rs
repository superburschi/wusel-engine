// SPDX-License-Identifier: GPL-3.0-or-later

//! The key for other pictures while the land of Settlers I, II and IV could be seen in 3D and nobody has switched
//! that on: whoever presses it in a match is asked whether they want it. What it still needs is loaded while the
//! match goes on, and then the land is in 3D by itself. Whoever plays in 3D and has trees and stones from an older
//! version, which lack what this match needs, is asked the same as soon as it begins.

use super::{library, over, sources};
use crate::{Running, fade, options, remembered, solid};
use wusel_library::{Library, State};
use wusel_match::GameId;
use wusel_menu::Solid;

/// The free trees and stones in the library, and how much that is to load.
const PACK: &str = "s2/own-models/wild";
const MEGABYTES: u32 = 61;

/// What somebody has said, in `remembered.json`: nobody is asked twice.
const ANSWER: &str = "view_3d_answer";
/// They do not want it.
const NO: &str = "no";
/// They know that a game is missing for it: with that game they can be asked again.
const NO_GAME: &str = "no-game";

/// The newest pack that somebody with an older one has been asked about by itself, in the same file.
const RENEW: &str = "view_3d_renew";

/// What it takes to see the land in 3D.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    /// Everything is here.
    Nothing,
    Pack,
    /// The pack that is here is too old for this match.
    NewPack,
    /// A game it is made of: its people and houses, or its ground.
    Game(&'static str),
}

impl Needs {
    /// In a match with these games. `None`: it cannot be shown on this computer.
    fn now(games: &[GameId]) -> Option<Needs> {
        match solid::lacks() {
            None if !solid::offered() => None,
            None => Some(if solid::suits(games) { Needs::Nothing } else { Needs::NewPack }),
            Some(solid::FREE) => Some(Needs::Pack),
            Some(game) => Some(Needs::Game(game)),
        }
    }

    /// Whether to ask somebody who has given this answer before.
    fn asks(self, answer: Option<&str>) -> bool {
        match answer {
            None => true,
            Some(NO_GAME) => !matches!(self, Needs::Game(_)),
            Some(_) => false,
        }
    }

    /// For the page that asks.
    pub(super) fn told(self) -> Solid<'static> {
        match self {
            Needs::Nothing => Solid::Ready,
            Needs::Pack => Solid::Load(MEGABYTES),
            // (to whoever has never played in 3D that is as good as nothing)
            Needs::NewPack if !options::wants_solid() => Solid::Load(MEGABYTES),
            Needs::NewPack => Solid::Renew(MEGABYTES),
            Needs::Game(game) => Solid::Buy(game),
        }
    }
}

/// Matches with these games can be seen in 3D.
fn is_able(games: &[GameId]) -> bool {
    games.iter().all(|g| matches!(g, GameId::S1 | GameId::S2)) || games.iter().all(|g| *g == GameId::S4)
}

/// What to ask in a match with these games, if anything.
fn question(games: &[GameId]) -> Option<Needs> {
    if options::wants_solid() {
        // (it is in 3D already, or could be if the pack were newer: there is no other way to load that here)
        return Needs::now(games).filter(|n| *n == Needs::NewPack && is_able(games));
    }
    let may = options::may_switch_pictures() && crate::simple::instead("view_3d").is_none();
    if !may || !is_able(games) {
        return None;
    }
    let (needs, said) = (Needs::now(games), remembered::get(ANSWER));
    log::info!("the land in 3D: {}, needs {needs:?}, said before: {said}", if needs.is_some() { "possible" } else { "not on this computer" });
    needs.filter(|n| n.asks(said.as_str()))
}

/// Whose graphics the key switches.
fn whose(r: &Running) -> fade::Asked {
    if r.table.is_some() { fade::Asked::Table } else { fade::Asked::Scene }
}

/// The games of the match.
fn games(r: &Running) -> Vec<GameId> {
    let table = r.table.as_ref().map(|t| t.session.running());
    table.or(r.scene.as_ref().map(|s| s.session.running())).map(|m| m.games()).unwrap_or_default()
}

/// Somebody has pressed the key in a match.
pub(crate) fn pressed(r: &mut Running) {
    match Some(games(r)).filter(|_| r.fetch.is_none()).and_then(|g| question(&g)) {
        Some(needs) => {
            if matches!(needs, Needs::Game(_)) {
                remembered::set(ANSWER, NO_GAME.into());
            }
            over::open(r, over::Goal::Solid(needs));
        }
        None => r.fade.ask(whose(r)),
    }
}

/// The pages have closed over it.
pub(super) fn answered(r: &mut Running, yes: bool) {
    let needs = Needs::now(&games(r));
    if !yes {
        // (they like 3D, only not now; nobody may have pressed a key)
        if needs == Some(Needs::NewPack) && options::wants_solid() {
            return;
        }
        if !matches!(needs, Some(Needs::Game(_))) {
            remembered::set(ANSWER, NO.into());
        }
        // (then the key does what it does without 3D)
        return r.fade.ask(whose(r));
    }
    options::choose([("view_3d", 1)]);
    match needs {
        Some(Needs::Pack | Needs::NewPack) => r.fetch = Some(Fetch { library: library::start(), asked: false }),
        _ => tell(r, None, Some(&tr!("look-now-3d"))),
    }
}

/// `loads`: how far it is, for as long as that takes.
fn tell(r: &mut Running, loads: Option<String>, message: Option<&str>) {
    if let Some(t) = &mut r.table {
        t.loads = loads;
        message.iter().for_each(|m| t.message(m));
    } else if let (Some(s), Some(text)) = (&mut r.scene, loads.or(message.map(Into::into))) {
        s.ui.push_state(text);
    }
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
            State::Installed | State::AlreadyThere(_) => Step::Done,
            State::Failed(e) => Step::Failed(library::why(&e)),
            State::Unknown | State::OnlyOnPage | State::Offline => Step::Failed(tr!("lib-gone")),
            State::Available | State::Update | State::Waiting => Step::Loads(0),
            State::Loading { done, total } | State::Paused { done, total } => Step::Loads((done * 100 / total.max(1)) as u32),
            State::Unpacking { .. } | State::Checking => Step::Loads(100),
        })
    }
}

/// Somebody who plays in 3D has a pack that is too old for this match: they are asked once whether to load the new
/// one. Else they would wonder why it is flat.
fn offer_new(r: &mut Running) {
    if r.over.is_some() || r.fetch.is_some() || !options::wants_solid() || !options::on("view_3d") {
        return;
    }
    let games = games(r);
    if games.is_empty() || question(&games) != Some(Needs::NewPack) {
        return;
    }
    let newest = solid::newest(&games);
    if remembered::get(RENEW).as_str() != Some(&newest) {
        log::info!("the pack for 3D is too old for a match with {games:?}");
        remembered::set(RENEW, newest.into());
        over::open(r, over::Goal::Solid(Needs::NewPack));
    }
}

/// Before each frame of a match.
pub(super) fn look(r: &mut Running) {
    offer_new(r);
    let Some(fetch) = r.fetch.as_mut().filter(|_| r.table.is_some() || r.scene.is_some()) else {
        r.fetch = None; // (the match has ended: what is here of it stays)
        return;
    };
    match fetch.step() {
        None => return,
        Some(Step::Loads(percent)) => return tell(r, Some(tr!("look-3d-loads", percent = percent)), None),
        Some(Step::Done) => {
            sources::know_packs(&fetch.library);
            // (it has changed what the match can show)
            options::choose([("view_3d", 1)]);
            tell(r, None, Some(&tr!("look-now-3d")));
        }
        Some(Step::Failed(why)) => {
            tell(r, None, Some(&tr!("look-3d-not-loaded", why = why.as_str())));
        }
    }
    r.fetch = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn nobody_is_asked_twice() {
        let all = [Needs::Nothing, Needs::Pack, Needs::NewPack, Needs::Game(solid::MODELS)];
        assert_eq!(all.map(|n| n.asks(None)), [true; 4]);
        assert_eq!(all.map(|n| n.asks(Some(NO))), [false; 4]);
        // the game has come since
        assert_eq!(all.map(|n| n.asks(Some(NO_GAME))), [true, true, true, false]);
    }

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
