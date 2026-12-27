// SPDX-License-Identifier: GPL-3.0-or-later

//! Waiting for what the player's browser loads.

use crate::common::*;
use std::path::Path;
use std::time::{Duration, SystemTime};
use wusel_library::waiting::{Waited, Waiting, Watcher};

/// As the makers' archive is, with a program that is not taken.
fn fine() -> Vec<u8> {
    let page = vec![7; 1000];
    zip(&[("paks/20/20-0.dds", &page), ("paks/20/20-0.json", b"{}"), ("paks-lite/20/20-0.dds", &page[..500]), ("settings/hd-settings.json", b"{}"), ("lib/patch.dll", &page)])
}

/// Of these files 1504 bytes are taken.
const NEEDS: u64 = 1504;

fn waiting(folder: &Path) -> Waiting {
    let mut w = Waiting::new("hd-patch", folder.into(), folder.into(), SystemTime::now());
    assert_eq!(w.bytes, Some(2_159_913_124));
    w.bytes = None;
    w
}

fn later(seconds: u64) -> SystemTime {
    SystemTime::now() + Duration::from_secs(seconds)
}

const PLENTY: &dyn Fn() -> Option<u64> = &|| Some(1 << 40);

#[test]
fn until_the_file_is_finished() {
    let f = Folder::new();
    let mut w = waiting(&f.0);
    assert_eq!(w.look_with(later(0), PLENTY), Waited::ForFile);
    // Firefox keeps the place with an empty file, others have only their own
    let all = fine();
    let path = f.file("assets (1).zip", b"");
    let part = f.file("assets (1).zip.part", &all[..200]);
    f.file("Unconfirmed 1234.crdownload", &all);
    f.file("other.zip.opdownload", &all);
    assert_eq!(w.look_with(later(20), PLENTY), Waited::ForFile);
    // (a browser that writes under the name itself: half of it, then all, beside its own part)
    f.file("assets (1).zip", &all[..all.len() / 2]);
    assert_eq!(w.look_with(later(40), PLENTY), Waited::ForFile);
    f.file("assets (1).zip", &all);
    assert_eq!(w.look_with(later(60), PLENTY), Waited::ForFile);
    std::fs::remove_file(part).unwrap();
    assert_eq!(w.look_with(later(80), PLENTY), Waited::Found(path));
}

/// Just written may mean: more is to come.
#[test]
fn a_file_that_still_grows() {
    let f = Folder::new();
    let mut w = waiting(&f.0);
    let path = f.file("assets.zip", &fine());
    assert_eq!(w.look_with(later(0), PLENTY), Waited::ForFile);
    assert_eq!(w.look_with(later(3), PLENTY), Waited::ForFile);
    assert_eq!(w.look_with(later(6), PLENTY), Waited::Found(path));
}

#[test]
fn a_wrong_file_is_left_alone() {
    let f = Folder::new();
    let mut w = waiting(&f.0);
    f.file("assets.zip", &zip(&[("holiday/beach.jpg", b"sand"), ("notes.txt", b"bread")]));
    f.file("broken.zip", b"PK\x03\x04 and then nothing");
    f.file("page.html", &fine());
    assert_eq!(w.look_with(later(20), PLENTY), Waited::ForFile);
    // the right one beside them
    let path = f.file("assets (1).zip", &fine());
    assert_eq!(w.look_with(later(40), PLENTY), Waited::Found(path.clone()));
    // one that has been tried is not tried again
    assert_eq!(waiting(&f.0).without(&path).look_with(later(40), PLENTY), Waited::ForFile);
}

/// Files from before somebody asked are theirs; only the very file is taken.
#[test]
fn a_file_from_before() {
    let f = Folder::new();
    let all = fine();
    let path = f.file("assets.zip", &all);
    let tomorrow = later(86_400);
    let mut w = waiting(&f.0);
    w.since = tomorrow;
    assert_eq!(w.look_with(tomorrow, PLENTY), Waited::ForFile);
    w.bytes = Some(all.len() as u64);
    assert_eq!(w.look_with(tomorrow, PLENTY), Waited::Found(path));
}

#[test]
fn too_little_room() {
    let f = Folder::new();
    let mut w = waiting(&f.0);
    let path = f.file("assets.zip", &fine());
    let before = std::fs::read(&path).unwrap();
    assert_eq!(w.look_with(later(20), &|| Some(1000)), Waited::ForRoom { needs: NEEDS, free: 1000 });
    assert_eq!(std::fs::read(&path).unwrap(), before);
    // somebody has made room, or the system cannot tell
    assert_eq!(w.look_with(later(23), &|| Some(NEEDS)), Waited::Found(path.clone()));
    assert_eq!(w.look_with(later(26), &|| None), Waited::Found(path));
}

#[test]
fn a_thread_tells_it() {
    let f = Folder::new();
    let all = fine();
    let path = f.file("assets.zip", &all);
    std::fs::File::options().write(true).open(&path).unwrap().set_modified(SystemTime::now() - Duration::from_secs(30)).unwrap();
    let w = Watcher::start(waiting(&f.0)).unwrap();
    let until = std::time::Instant::now() + Duration::from_secs(20);
    let news = loop {
        if let Some(n) = w.news() {
            break n;
        }
        assert!(std::time::Instant::now() < until);
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(news, Waited::Found(path));
}
