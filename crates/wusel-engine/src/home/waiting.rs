// SPDX-License-Identifier: GPL-3.0-or-later

//! Whoever has the browser load a file gets it set up without another press:
//! from then on the program looks for it in the folder of downloads, for some
//! days and after a restart, too. Without that press nobody looks there.
//! During a match nothing is unpacked: the pages are gone then, and the next
//! ones begin where it stopped.

use super::{Home, gather, library::why, sources};
use crate::{hd, options, remembered};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use wusel_library::waiting::{Waited, Waiting, Watcher};
use wusel_library::{Error, Got, known};
use wusel_menu::world::Waits;

/// In what is remembered.
const KEY: &str = "awaits";
/// Whoever has not loaded it by then does not want it any more.
const DAYS: u64 = 7;
/// The message that changes while it is set up.
const NOTE: &str = "awaited";

pub(super) struct Awaited {
    source: String,
    since: SystemTime,
    /// `None` over a match, and while the file is being set up.
    watcher: Option<Watcher>,
    stands: Waits,
    /// It is being set up.
    file: Option<PathBuf>,
    /// The player has shown us this file.
    by_hand: bool,
    /// The hundredths in the message.
    told: Option<i32>,
}

impl Awaited {
    pub(super) fn is_busy(&self) -> bool {
        self.file.is_some()
    }
}

fn seconds(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// What is remembered, if it is not too old.
fn read(v: &Value, now: SystemTime) -> Option<(String, SystemTime)> {
    let since = UNIX_EPOCH.checked_add(Duration::from_secs(v["since"].as_u64()?))?;
    // (a clock that was wrong: as if it were asked for now)
    let age = now.duration_since(since).unwrap_or_default();
    let source = v["source"].as_str().filter(|s| known::find(s).is_some_and(|k| k.browser.is_some()))?;
    (age < Duration::from_secs(DAYS * 86_400)).then(|| (source.into(), since.min(now)))
}

/// In the thousands that browsers count in.
pub(super) fn gigabytes(bytes: u64) -> String {
    wusel_menu::words::decimal(gather::language(), &format!("{:.1}", bytes as f64 / 1e9))
}

/// So much has to be there: never less than it is.
pub(super) fn needed(bytes: u64) -> String {
    gigabytes(bytes.div_ceil(100_000_000).saturating_mul(100_000_000))
}

fn name_of(source: &str) -> &str {
    known::find(source).map_or(source, |k| &k.name)
}

impl Home {
    fn may_look(&self) -> bool {
        self.menu.world.can.downloads && !self.menu.world.no_access
    }

    fn waiting(&self, source: &str, since: SystemTime) -> Option<Waiting> {
        let new = Waiting::new(source, sources::downloads()?, gather::library_folders().data, since);
        Some(self.tried.iter().fold(new, |w, path| w.without(path)))
    }

    /// The player wants this file. True if it is there already, and no browser is needed.
    pub(super) fn await_file(&mut self, source: &str) -> bool {
        if !self.may_look() || self.awaited.as_ref().is_some_and(|a| a.file.is_some()) {
            return false;
        }
        let now = SystemTime::now();
        let since = self.awaited.take().filter(|a| a.source == source).map_or(now, |a| a.since);
        let Some(mut waiting) = self.waiting(source, since) else { return false };
        remembered::set(KEY, json!({ "source": source, "since": seconds(since) }));
        let first = waiting.look(now);
        self.awaited = Some(Awaited { source: source.into(), since, watcher: None, stands: Waits::ForFile, file: None, by_hand: false, told: None });
        self.watch_again();
        let there = first != Waited::ForFile;
        self.waited(first);
        there
    }

    fn watch_again(&mut self) {
        // (what belongs to a match leaves the disk and the processor to it)
        if self.below.is_some() {
            return;
        }
        let Some((source, since)) = self.awaited.as_ref().map(|a| (a.source.clone(), a.since)) else { return };
        let watcher = self.waiting(&source, since).and_then(|w| Watcher::start(w).ok());
        if let Some(a) = &mut self.awaited {
            (a.watcher, a.file, a.by_hand) = (watcher, None, false);
        }
    }

    fn waited(&mut self, news: Waited) {
        let Some(a) = &mut self.awaited else { return };
        match news {
            Waited::ForFile => a.stands = Waits::ForFile,
            Waited::ForRoom { needs, free } => {
                a.stands = Waits::ForRoom { needs, free };
                if self.menu.page() != "sources" {
                    let text = tr!("waited-no-room", name = name_of(&a.source), needs = needed(needs).as_str(), free = gigabytes(free).as_str());
                    self.ui.notify(&text, 10.0);
                }
            }
            Waited::Found(path) if self.below.is_none() => {
                let source = a.source.clone();
                self.hand_over(vec![path], Some(source), false);
                if let Some(a) = &mut self.awaited {
                    a.by_hand = false;
                }
            }
            Waited::Found(_) => {}
        }
    }

    /// Something is handed over: perhaps what is waited for.
    pub(super) fn handed_for(&mut self, files: &[PathBuf], source: Option<&str>) {
        if let ([file], Some(a)) = (files, &mut self.awaited)
            && a.file.is_none()
            && source == Some(&a.source)
        {
            (a.file, a.by_hand, a.watcher, a.stands) = (Some(file.clone()), true, None, Waits::ForFile);
        }
    }

    pub(super) fn is_awaited(&self, file: &Path) -> bool {
        self.awaited.as_ref().is_some_and(|a| a.file.as_deref() == Some(file))
    }

    /// What became of it; words if something has to be said in full.
    pub(super) fn set_up(&mut self, file: &Path, result: Result<Got, Error>) -> Option<String> {
        self.ui.end_note(NOTE);
        let a = self.awaited.as_mut()?;
        a.told = None;
        let (source, by_hand) = (a.source.clone(), a.by_hand);
        match result {
            Ok(_) => {
                self.stop_waiting();
                if !self.shelf.library.is_on(&source) {
                    self.shelf.library.switch(&source, true);
                }
                self.shelf_changed();
                if source == sources::HD && options::value("hd_graphics") == 0 {
                    options::choose([("hd_graphics", options::best("hd_graphics"))]);
                }
                self.options_changed();
                let shown = source != sources::HD || hd::on();
                let text = if shown { tr!("waited-ready", name = name_of(&source)) } else { tr!("waited-ready-off", name = name_of(&source)) };
                self.ui.notify(&text, 12.0);
                None
            }
            Err(Error::Stopped) => {
                self.stop_waiting();
                None
            }
            Err(e) if super::settling::is_loaded(file) => {
                self.stop_waiting();
                self.finer_failed(&e);
                None
            }
            // (somebody else has filled the disk since we looked)
            Err(Error::NoRoom { .. }) if !by_hand => {
                self.watch_again();
                None
            }
            Err(e) => {
                self.tried.push(file.into());
                if by_hand { self.watch_again() } else { self.stop_waiting() }
                Some(why(&e))
            }
        }
    }

    /// The program has loaded this file by itself: it is set up like one that somebody waited for.
    pub(super) fn set_up_loaded(&mut self, source: &str, file: PathBuf) {
        self.awaited = Some(Awaited { source: source.into(), since: SystemTime::now(), watcher: None, stands: Waits::ForFile, file: None, by_hand: false, told: None });
        self.hand_over(vec![file], Some(source.into()), false);
        if let Some(a) = &mut self.awaited {
            a.by_hand = false;
        }
    }

    /// Nobody looks for it any more.
    pub(super) fn stop_waiting(&mut self) {
        if self.awaited.take().is_some() {
            self.ui.end_note(NOTE);
        }
        remembered::set(KEY, Value::Null);
    }

    /// Every frame. True if the page has to be drawn again.
    pub(super) fn look_waiting(&mut self) -> bool {
        if !std::mem::replace(&mut self.recalled, true) && self.may_look() {
            let was = remembered::get(KEY);
            match read(&was, SystemTime::now()) {
                Some((source, since)) => {
                    self.awaited = Some(Awaited { source, since, watcher: None, stands: Waits::ForFile, file: None, by_hand: false, told: None });
                    self.watch_again();
                }
                None if !was.is_null() => remembered::set(KEY, Value::Null),
                None => {}
            }
        }
        // (it has come in another way)
        let here = |a: &Awaited| a.file.is_none() && self.menu.world.sources.iter().any(|s| s.id == a.source && !s.here.is_empty());
        if self.awaited.as_ref().is_some_and(here) {
            self.stop_waiting();
        }
        if let Some(news) = self.awaited.as_ref().and_then(|a| a.watcher.as_ref()?.news()) {
            self.waited(news);
        }
        let part = self.awaited.as_ref().and_then(|a| a.file.as_ref()).and_then(|file| {
            let (paths, part) = self.shelf.library.handing()?;
            paths.contains(file).then(|| (part * 100.0).round() / 100.0)
        });
        self.tell_part(part);
        let mut changed = false;
        for s in &mut self.menu.world.sources {
            let now = self.awaited.as_ref().filter(|a| a.source == s.id).map_or((None, None), |a| (part, Some(a.stands)));
            changed |= (s.busy, s.waits) != now;
            (s.busy, s.waits) = now;
        }
        changed
    }

    /// On all pages but the one that shows it anyway.
    fn tell_part(&mut self, part: Option<f32>) {
        let part = part.filter(|_| self.menu.page() != "sources").map(|p| (p * 100.0) as i32);
        let Some(a) = self.awaited.as_mut().filter(|a| a.told != part) else { return };
        a.told = part;
        match part {
            Some(n) => self.ui.notify_of(NOTE, &tr!("waited-now", name = name_of(&a.source), part = n as i64), 3600.0),
            None => self.ui.end_note(NOTE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembered_for_some_days() {
        let at = |s: u64| UNIX_EPOCH + Duration::from_secs(s);
        let v = json!({ "source": "hd-patch", "since": 1_000_000 });
        assert_eq!(read(&v, at(1_000_100)), Some(("hd-patch".into(), at(1_000_000))));
        assert_eq!(read(&v, at(1_000_000 + 6 * 86_400)), Some(("hd-patch".into(), at(1_000_000))));
        assert_eq!(read(&v, at(1_000_000 + 7 * 86_400)), None);
        // the clock was wrong then
        assert_eq!(read(&v, at(5_000)), Some(("hd-patch".into(), at(5_000))));
        for v in [Value::Null, json!({ "source": "winter-skin", "since": 1 }), json!({ "source": "hd-patch" }), json!({ "source": "hd-patch", "since": u64::MAX })] {
            assert_eq!(read(&v, at(10)), None, "{v}");
        }
    }

    #[test]
    fn never_less_than_it_is() {
        assert_eq!([needed(4_961_000_001), needed(5_000_000_000), gigabytes(4_961_000_001)].map(|t| t.replace(',', ".")), ["5.0", "5.0", "5.0"]);
        assert_eq!([needed(4_910_000_000), gigabytes(4_910_000_000)].map(|t| t.replace(',', ".")), ["5.0", "4.9"]);
    }
}
