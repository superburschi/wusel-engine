//! What was played last, for "Continue" (`warp.rs`): it is kept on this machine, for each account in
//! its own folder, with everything that is needed here. It is progress like any other: only with the
//! switch of the account page on does it go to the account as well (key `_wz.warp`), and then without
//! any path. A path has the name of whoever uses this computer in it and is of no use elsewhere; the
//! other machine looks for the savegame and the map by their names.
//!
//! Earlier versions sent it always, and with paths. Their records are still understood; with the
//! switch off they are emptied, else written anew ([`settle`]).

use serde_json::Value;
use std::path::{Path, PathBuf};
use warpzone_core::sync::Store;
use warpzone_kit::sync::keys::WARP;
use warpzone_kit::warp::{FileKv, KvStore};
use wusel_engine::savegame;

/// In the account's own folder.
const FILE: &str = "last-game.json";

/// The records of one account: here, and in the account if its player wants that.
pub struct LastGame {
    here: FileKv,
    account: Store,
}

fn there(account: &Store) -> Option<Value> {
    account.get(WARP).ok().flatten()
}

impl LastGame {
    /// `None`: there is no folder for it.
    pub fn open(account: Store) -> Option<LastGame> {
        let file = crate::accounts::save_dir_of(account.account())?.join(FILE);
        let mut here = FileKv::open(&file);
        if here.get(WARP).is_none() {
            // (once: up to now it was only among what is sent)
            let before = there(&account).unwrap_or_else(|| Value::Object(Default::default()));
            if let Err(e) = here.set(WARP, before) {
                log::info!("last game: {e}");
            }
        }
        Some(LastGame { here, account })
    }
}

impl KvStore for LastGame {
    /// The later one counts, for each set of players.
    fn get(&self, key: &str) -> Option<Value> {
        let here = self.here.get(key)?;
        match there(&self.account) {
            Some(there) if key == WARP && crate::cloud::is_on(&self.account) => Some(both(&here, &there)),
            _ => Some(here),
        }
    }

    fn set(&mut self, key: &str, value: Value) -> warpzone_kit::Result<()> {
        if crate::cloud::is_on(&self.account) {
            self.account.set_queued(key, to_send(&value))?;
        }
        // (if it was switched off, `settle` empties what is there: once that is known)
        self.here.set(key, value)
    }
}

/// How it has to be in the account. `read`: what is there now is known (else only what must not go
/// out is dealt with: the switch may be another one by now, and another machine may have played since).
/// `true`: there is something to send.
pub fn settle(account: &Store, read: bool) -> bool {
    // (this also keeps here what earlier versions had only there)
    let Some(mut last) = LastGame::open(account.clone()) else { return false };
    let Some(there) = there(account) else {
        return read && crate::cloud::is_on(account) && last.get(WARP).is_some_and(|all| all != Value::Object(Default::default()) && last.set(WARP, all).is_ok());
    };
    // (what waits to be sent since an earlier version goes out with the first request)
    if !read && account.status().is_ok_and(|s| s.queued == 0) {
        return false;
    }
    if !crate::cloud::is_on(account) {
        return account.set_queued(WARP, Value::Null).is_ok();
    }
    let Some(all) = last.get(WARP) else { return false };
    to_send(&all) != there && last.set(WARP, all).is_ok()
}

/// The records of all sets of players, here and in the account.
fn both(here: &Value, there: &Value) -> Value {
    let (Some(here), Some(there)) = (here.as_object(), there.as_object()) else { return here.clone() };
    let mut all = here.clone();
    let when = |v: Option<&Value>| v.and_then(|v| v["updated_at"].as_i64()).unwrap_or(0);
    for (set, theirs) in there.iter().filter(|(set, v)| when(Some(v)) > when(here.get(*set))) {
        let mut theirs = theirs.clone();
        if let (Some(s), Some(own)) = (theirs.get_mut("settings"), here.get(set).map(|o| &o["settings"])) {
            *s = known("settings", s, own);
        }
        all.insert(set.clone(), theirs);
    }
    all.into()
}

/// Whatever is the same as here is taken from here: that has the whole paths.
fn known(key: &str, there: &Value, here: &Value) -> Value {
    match (there, here) {
        _ if member(key, here) == *there => here.clone(),
        (Value::Object(t), Value::Object(h)) => t.iter().map(|(k, v)| (k.clone(), h.get(k).map_or_else(|| v.clone(), |h| known(k, v, h)))).collect(),
        _ => there.clone(),
    }
}

const SEPARATORS: [char; 2] = ['/', '\\'];

/// The last part of a path, of whatever system.
pub fn name_of(path: &str) -> &str {
    path.trim_end_matches(SEPARATORS).rsplit(SEPARATORS).next().unwrap_or_default()
}

/// The same without any path. A map of the game itself keeps its place among the game's maps, as a
/// list: `["Map", "User", "a.map"]`.
fn to_send(all: &Value) -> Value {
    match all {
        Value::String(s) if s.contains(SEPARATORS) => name_of(s).into(),
        Value::Array(a) => a.iter().map(to_send).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.replace(SEPARATORS, "_"), member(k, v))).collect(),
        v => v.clone(),
    }
}

fn member(key: &str, value: &Value) -> Value {
    match (key, value) {
        ("map", Value::String(s)) => {
            let parts: Vec<&str> = s.split(SEPARATORS).collect();
            let of_the_game = parts.len() > 1 && parts[0].eq_ignore_ascii_case("map") && !parts.contains(&"..");
            if of_the_game { parts.into() } else { to_send(value) }
        }
        // (an online match is saved on the machine of its host only)
        ("online", Value::Object(o)) => {
            let mut o = o.clone();
            if let Some(save) = o.get_mut("save") {
                *save = Value::Null;
            }
            to_send(&o.into())
        }
        _ => to_send(value),
    }
}

/// The savegame of a record on this machine. One without a folder, or with that of another machine,
/// is the one of that name here, if it is not older than the record (`when`).
pub fn save_here(save: &str, when: i64) -> Option<PathBuf> {
    if let Some(there) = Path::new(save).parent().filter(|p| *p != Path::new("")).and_then(|_| savegame::now_at(Path::new(save))) {
        return Some(there);
    }
    let name = Path::new(name_of(save));
    let stem = name.file_stem()?.to_str()?;
    // (the other machine may have an earlier release, where the ending says of what it is)
    let kind = savegame::EARLIER.iter().find(|e| name.extension().is_some_and(|x| x == e.0)).map(|e| e.1);
    // (what is fetched from the account and has that name here already is "name (2)")
    let same = |p: &Path| {
        let rest = p.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix(stem));
        kind.is_none_or(|k| savegame::kind_of(p) == Some(k)) && rest.is_some_and(|r| r.is_empty() || r.starts_with(" (") && r.ends_with(')'))
    };
    let all = crate::cloud::own_saves().into_iter().filter(|p| same(p));
    // (writing it takes a moment, and no two clocks are the same)
    all.max_by_key(|p| crate::cloud::written(p)).filter(|p| crate::cloud::written(p) + 60 >= when)
}

/// The map of a record on this machine, whether it is there or not: `data` is the game's folder.
pub fn map_here(map: &Value, data: &Path) -> Option<PathBuf> {
    let parts: Vec<&str> = match map {
        Value::String(s) if wusel_match::setup::random::is_name(Path::new(s)) => return Some(s.into()),
        Value::String(s) if Path::new(s).is_absolute() && Path::new(s).is_file() => return Some(s.into()),
        Value::String(s) => s.split(SEPARATORS).filter(|p| !p.is_empty()).collect(),
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
        _ => return None,
    };
    let name = parts.last()?;
    let own = wusel_engine::paths::user_dir().join("maps").join(name);
    let inside = parts.iter().fold(data.to_path_buf(), |p, part| p.join(part));
    Some(if !inside.is_file() && own.is_file() { own } else { inside })
}

/// The map's name for people.
pub fn map_name(map: &Value) -> String {
    let last = map.as_array().and_then(|a| a.last()).unwrap_or(map);
    let name = Path::new(name_of(last.as_str().unwrap_or_default())).file_stem();
    name.map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use warpzone_protocol::sync::{Ask, Prefs};

    /// `None`: this process only started the one that does the test.
    fn begun(name: &str) -> Option<(PathBuf, Store)> {
        let env = [("WARPZONE_LAUNCHED", "1"), ("WARPZONE_SERVER", "http://127.0.0.1:9")];
        let home = crate::accounts::tests::alone_in("last_game", name, &env)?;
        crate::test_platform();
        Some((home, crate::cloud::own_store().unwrap().1))
    }

    fn keep(store: &Store, on: bool) {
        store.set_prefs(Prefs { upload: if on { Ask::Always } else { Ask::Ask }, download: Ask::Ask }).unwrap();
    }

    fn save(name: &str) -> PathBuf {
        let path = wusel_engine::paths::saves_dir().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        // (as one of Settlers IV begins)
        std::fs::write(&path, format!("S4SAVE02{name}")).unwrap();
        path
    }

    fn launch(map: PathBuf) -> wusel_engine::launch::Launch {
        wusel_engine::launch::Launch {
            map,
            difficulty: 1,
            slots: None,
            tribes: vec![2],
            start_resources: None,
            mode: Some(1),
            views: Vec::new(),
            changes: Default::default(),
        }
    }

    fn resumed() -> Option<PathBuf> {
        match crate::warp::start() {
            Some(crate::warp::Start::Resume(p)) => Some(p),
            _ => None,
        }
    }

    fn strings(v: &Value, all: &mut Vec<String>) {
        match v {
            Value::String(s) => all.push(s.clone()),
            Value::Array(a) => a.iter().for_each(|v| strings(v, all)),
            Value::Object(o) => o.iter().for_each(|(k, v)| {
                all.push(k.clone());
                strings(v, all);
            }),
            _ => {}
        }
    }

    /// A path in the account tells what somebody's computer calls them. Whatever this program sends
    /// is looked through here: a new value with a path in it is found, whoever adds it.
    #[test]
    fn nothing_sent_has_a_path() {
        let Some((home, store)) = begun("nothing_sent_has_a_path") else { return };
        wusel_engine::platform::get().init();
        keep(&store, true);
        let cloud = crate::cloud::Cloud::start().unwrap();
        let map = home.join("Maps of mine/The Bay.map");
        std::fs::create_dir_all(map.parent().unwrap()).unwrap();
        std::fs::write(&map, "x").unwrap();
        crate::warp::record_new(&launch(map.clone()));
        let path = save("Last game.wuselsave");
        crate::warp::record_save(&path);
        crate::cloud::saved(&path);
        crate::warp::record_online(&map, &[(1, None)], 2, 1, 2);
        crate::warp::record_online_save(&wusel_engine::savegame::network_dir().join("Warp game.wuselsave"));
        store.set("progress", json!(["co_r01"])).unwrap();
        store.set("settings", wusel_engine::settings::get().portable()).unwrap();
        cloud.send_new();

        let mut all = Vec::new();
        for (key, value) in store.entries().unwrap() {
            strings(&json!({ key: value }), &mut all);
        }
        for s in store.saves().unwrap() {
            strings(&json!([s.name, s.meta]), &mut all);
        }
        assert!(["Last game.wuselsave", "The Bay.map", "co_r01"].iter().all(|n| all.iter().any(|s| s == n)), "{all:?}");
        let folder = home.file_name().unwrap().to_str().unwrap();
        for s in &all {
            assert!(!s.contains(SEPARATORS) && !s.contains(folder), "{s:?} is sent");
        }
        // nor what this computer is called
        assert_eq!(warpzone_core::sync::device_name(), std::env::consts::OS);
        // and here everything is still known
        assert_eq!(resumed(), Some(path));
        assert!(crate::warp::online().unwrap().map == Some(map));
    }

    /// With the switch off nobody's record goes out, and "Continue" works all the same: otherwise
    /// saying no would cost people what the launcher's button is for.
    #[test]
    fn switched_off_it_stays_here() {
        let Some((_, store)) = begun("switched_off_it_stays_here") else { return };
        let path = save("Evening.wuselsave");
        crate::warp::record_save(&path);
        assert!(there(&store).is_none() && !store.entries().unwrap().contains_key(WARP));
        assert_eq!(resumed(), Some(path.clone()));
        // switched on it goes there, and off again it is taken back
        keep(&store, true);
        assert!(settle(&store, true) && there(&store).is_some());
        assert!(!settle(&store, true), "nothing new");
        keep(&store, false);
        assert!(settle(&store, false) && there(&store).is_none());
        assert_eq!(resumed(), Some(path));
    }

    /// Whoever updates has a record with a path in the account, with the switch off as well. It has
    /// to go from there, and what they played last must not be forgotten.
    #[test]
    fn records_of_earlier_versions() {
        let Some((_, store)) = begun("records_of_earlier_versions") else { return };
        let path = save("Evening.wuselsave");
        let set = warpzone_kit::warp::player_set_key(&crate::warp::players());
        let record = |save: &str, when: i64| json!({ &set: { "mode": "free", "settings": { "map": "Map/User/a.map" }, "save": save, "updated_at": when } });
        store.set_queued(WARP, record(path.to_str().unwrap(), crate::cloud::written(&path))).unwrap();
        assert_eq!(resumed(), Some(path.clone()), "the launcher's button is before everything else");
        assert!(settle(&store, false) && there(&store).is_none());
        assert_eq!(resumed(), Some(path.clone()));

        // one of another machine: the savegame of that name, unless it is an older one
        keep(&store, true);
        let now = warpzone_kit::unix_now();
        // (that machine may have a release that calls it otherwise)
        for theirs in ["C:\\Users\\Anna\\saves\\Evening.s4save", "/home/anna/saves/Evening.wuselsave", "Evening.s4save"] {
            store.set_queued(WARP, record(theirs, now + 30)).unwrap();
            assert_eq!(resumed(), Some(path.clone()), "{theirs}");
            store.set_queued(WARP, record(theirs, now + 3600)).unwrap();
            assert_eq!(resumed(), None, "{theirs}");
        }
        store.set_queued(WARP, record("Evening.wsave", now + 30)).unwrap();
        assert_eq!(resumed(), None, "that is one of another game");
        store.set_queued(WARP, record("/home/anna/saves/Evening.wuselsave", now + 30)).unwrap();
        assert!(settle(&store, true));
        assert_eq!(there(&store).unwrap()[&set]["save"], "Evening.wuselsave");
        assert_eq!(there(&store).unwrap()[&set]["settings"]["map"], json!(["Map", "User", "a.map"]));
    }

    /// Before the account is read this machine knows only how the switch was the last time. It must
    /// not empty then what another machine has written since.
    #[test]
    fn nothing_is_taken_back_unread() {
        let Some((_, store)) = begun("nothing_is_taken_back_unread") else { return };
        store.set_queued(WARP, json!({ "x": { "save": "Noon.s4save", "updated_at": 5 } })).unwrap();
        // (as if that had come from the account: nothing waits)
        let folder = Path::new(&std::env::var_os("WARPZONE_HOME").unwrap()).join("accounts").join(crate::accounts::current());
        let journal = folder.join("sync").join(crate::wz::GAME_ID).join("journal.json");
        assert!(journal.is_file(), "{journal:?}");
        std::fs::write(&journal, r#"{"next": 9, "ops": []}"#).unwrap();
        assert!(!settle(&store, false) && there(&store).is_some());
        crate::warp::record_save(&save("Evening.wuselsave"));
        assert!(there(&store).is_some(), "nor does a match that begins at once");
        assert!(settle(&store, true) && there(&store).is_none());
    }

    #[test]
    fn maps_are_found_again() {
        crate::test_platform();
        let tmp = std::env::temp_dir().join(format!("wusel-last-map-{}", std::process::id()));
        std::fs::create_dir_all(tmp.join("Map/User")).unwrap();
        let map = tmp.join("Map/User/a.map");
        std::fs::write(&map, "x").unwrap();
        for v in [json!("Map/User/a.map"), json!(["Map", "User", "a.map"]), json!(map)] {
            assert_eq!(map_here(&v, &tmp), Some(map.clone()), "{v}");
            assert_eq!(map_name(&v), "a");
        }
        std::fs::remove_dir_all(&tmp).unwrap();
        // (only what is in the game's own folder keeps its place)
        for (map, sent) in [("/home/anna/a.map", "a.map"), ("D:/Spiele/a.map", "a.map"), ("Map/../../anna/a.map", "a.map"), ("a.map", "a.map")] {
            assert_eq!(to_send(&json!({ "map": map })), json!({ "map": sent }));
        }
    }

    /// What another machine played later counts; what is the same as here keeps its whole paths.
    #[test]
    fn the_later_one_counts() {
        let record = |save: Value, map: &str, when: i64| json!({ "save": save, "settings": { "map": map, "online": { "save": "/a/n.s4mp", "map": map } }, "updated_at": when });
        let here = json!({ "x": record(json!("/a/1.s4save"), "/a/m.map", 5), "y": record(Value::Null, "/a/m.map", 9) });
        let theirs = to_send(&json!({ "x": record(json!("/b/2.s4save"), "/b/m.map", 6), "y": record(Value::Null, "/b/o.map", 9), "z": 1 }));
        let all = both(&here, &theirs);
        assert_eq!((&all["x"]["save"], &all["x"]["settings"]), (&json!("2.s4save"), &here["x"]["settings"]));
        assert_eq!(all["y"], here["y"]);
        assert_eq!(both(&here, &to_send(&here)), here);
    }
}
