// SPDX-License-Identifier: GPL-3.0-or-later

//! Waiting for a file that the player's own browser loads: every few seconds
//! the names and sizes in one folder, and of what may be it the list of the
//! archive. Nothing is changed there, and nobody looks who was not asked to.

use crate::hand::{ARCHIVES, needed};
use crate::store::entries;
use crate::unpack::{self, Limits, has_ending};
use crate::{known, recognise};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, SystemTime};

/// Between two looks.
const PAUSE: Duration = Duration::from_secs(3);
/// A file that has not changed for so long is finished.
const STILL: Duration = Duration::from_secs(5);
/// The clock of the disk may be another one than ours.
const SLACK: Duration = Duration::from_secs(60);
/// One that cannot be opened may still be on its way.
const AGAIN: Duration = Duration::from_secs(60);
/// What browsers put behind the name of a file that is not finished.
const PARTS: [&str; 5] = ["part", "crdownload", "opdownload", "download", "partial"];

/// Where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Waited {
    /// The file is not there, or not finished.
    ForFile,
    /// It is there, but would not fit when unpacked.
    ForRoom { needs: u64, free: u64 },
    Found(PathBuf),
}

/// A file as it was when it was looked at.
type Mark = (PathBuf, u64, SystemTime);

fn mark(path: &Path) -> Option<Mark> {
    let m = path.metadata().ok().filter(|m| m.is_file())?;
    Some((path.into(), m.len(), m.modified().ok()?))
}

/// What is waited for, and what is known of the folder so far.
pub struct Waiting {
    /// Id of the known source.
    pub source: String,
    /// The player's downloads.
    pub folder: PathBuf,
    /// Where it will be unpacked.
    pub to: PathBuf,
    /// When the player asked for it: files from before are only taken if they have the size.
    pub since: SystemTime,
    /// How large the file should be.
    pub bytes: Option<u64>,
    seen: HashMap<PathBuf, Seen>,
}

struct Seen {
    mark: Mark,
    /// Like this since then.
    since: SystemTime,
    /// The list in it could not be read then.
    broken: Option<SystemTime>,
    /// It is something else.
    other: bool,
}

impl Waiting {
    pub fn new(source: &str, folder: PathBuf, to: PathBuf, since: SystemTime) -> Waiting {
        let bytes = known::find(source).and_then(|k| k.browser.as_ref()).map(|b| b.bytes);
        Waiting { source: source.into(), folder, to, since, bytes, seen: HashMap::new() }
    }

    /// Not this file as it is now: it has been tried.
    pub fn without(mut self, path: &Path) -> Waiting {
        if let Some(mark) = mark(path) {
            self.seen.insert(path.into(), Seen { mark, since: self.since, broken: None, other: true });
        }
        self
    }

    pub fn look(&mut self, now: SystemTime) -> Waited {
        let to = self.to.clone();
        self.look_with(now, &|| wusel_files::carry::room(&to))
    }

    /// `room`: how much fits where it will be unpacked.
    pub fn look_with(&mut self, now: SystemTime, room: &dyn Fn() -> Option<u64>) -> Waited {
        let all = entries(&self.folder);
        self.seen.retain(|p, _| all.contains(p));
        let mut waited = Waited::ForFile;
        for path in &all {
            let Some(needs) = self.is_it(path, &all, now) else { continue };
            match room().filter(|free| *free < needs) {
                Some(free) => waited = Waited::ForRoom { needs, free },
                None => return Waited::Found(path.clone()),
            }
        }
        waited
    }

    /// How much it needs when unpacked, if this is the file and it is finished.
    fn is_it(&mut self, path: &Path, all: &[PathBuf], now: SystemTime) -> Option<u64> {
        let name = path.file_name()?.to_str()?;
        // (a phone hides what it is still loading)
        if name.starts_with('.') || !has_ending(name, &ARCHIVES) {
            return None;
        }
        let new = mark(path).filter(|m| m.1 > 0)?;
        let changed = new.2;
        let is_new = || {
            let made = path.metadata().and_then(|m| m.created()).unwrap_or(changed);
            changed.max(made) + SLACK >= self.since
        };
        if self.bytes != Some(new.1) && !is_new() {
            return None;
        }
        let seen = self.seen.entry(path.into()).or_insert_with(|| Seen { mark: new.clone(), since: now, broken: None, other: false });
        if seen.mark != new {
            *seen = Seen { mark: new, since: now, broken: None, other: false };
        }
        let still = |since: SystemTime| now.duration_since(since).is_ok_and(|d| d >= STILL);
        if seen.other || !still(seen.since) && !still(changed) || PARTS.iter().any(|p| all.contains(&path.with_file_name(format!("{name}.{p}")))) {
            return None;
        }
        if seen.broken.is_some_and(|b| now.duration_since(b).is_ok_and(|d| d < AGAIN)) {
            return None;
        }
        let Ok(list) = unpack::list(path, Limits::LARGE) else {
            seen.broken = Some(now);
            return None;
        };
        let needs = known::recognise("", None, list.iter().map(|f| f.name.as_str()))
            .filter(|k| k.id == self.source)
            .and_then(|_| Some(needed(&list, &recognise::look(&list.iter().map(|f| f.name.as_str()).collect::<Vec<_>>())?)));
        seen.other = needs.is_none();
        needs
    }
}

/// Looks from a thread of its own (a folder may be on a slow disk) until the file is there or this
/// is dropped.
pub struct Watcher {
    news: Receiver<Waited>,
    _end: Sender<()>,
}

impl Watcher {
    pub fn start(mut waiting: Waiting) -> std::io::Result<Watcher> {
        let (tell, news) = channel();
        let (_end, ended) = channel::<()>();
        let work = move || {
            let mut last = Waited::ForFile;
            loop {
                let now = waiting.look(SystemTime::now());
                let done = matches!(now, Waited::Found(_));
                if now != last && tell.send(now.clone()).is_err() || done {
                    return;
                }
                last = now;
                if ended.recv_timeout(PAUSE) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
        };
        std::thread::Builder::new().name("waiting".into()).spawn(work)?;
        Ok(Watcher { news, _end })
    }

    /// What has changed since the last call.
    pub fn news(&self) -> Option<Waited> {
        self.news.try_iter().last()
    }
}
