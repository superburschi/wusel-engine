// SPDX-License-Identifier: GPL-3.0-or-later

//! Whether the files of Settlers IV are those of an edition we know. Whoever has changed them gets another game than
//! everybody else, and faults that nobody else can find: they are told once, and may go on all the same.
//!
//! `genuine.txt` has sums (SHA-256) of the files the rules read ([`wusel_game::rules::Rules::load`]) in the History Edition, the
//! Gold Edition of GOG and three editions on disc. They hardly differ, so there is one list for all: a file is right if any
//! of them has it like that. What the languages, patches of the pictures or other scripts of missions change is not in it, nor
//! the program of the game: names and pointers are read from it, and no rules, so it only has to be there. Maps are known by
//! their names; four that the History Edition has only from its makers' own tests are left out, as nobody would miss them.

use crate::paths;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use wusel_formats::install;
use wusel_match::copies::{self, Edition};
use wusel_match::GameId;

const KNOWN: &str = include_str!("genuine.txt");
/// Counted up when the list or what is made of it changes.
const FORM: u32 = 1;

/// What is not as in any edition we know.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Odd {
    /// Files of the rules, each with its sum here.
    pub changed: Vec<(String, String)>,
    /// Files of the rules that are missing, or the program of the game.
    pub missing: Vec<String>,
    pub maps: Vec<String>,
}

impl Odd {
    pub fn is_none(&self) -> bool {
        *self == Odd::default()
    }

    /// For the makers of the program: names of files, and sums. Not where they lie.
    pub fn words(&self) -> String {
        let changed = self.changed.iter().map(|(file, sum)| format!("changed: {file} {sum}"));
        let missing = self.missing.iter().map(|f| format!("missing: {f}"));
        let maps = (!self.maps.is_empty()).then(|| format!("no such map: {}", self.maps.join(", ")));
        changed.chain(missing).chain(maps).collect::<Vec<_>>().join("\n")
    }

    /// What does not work without the missing files, each once: the ends of the names of its texts (`page-odd-no-`…).
    /// Where no match begins, nothing else matters.
    pub fn lacks(&self) -> Vec<&'static str> {
        let mut all: Vec<_> = self.missing.iter().map(|f| lack(f)).collect();
        all.sort_unstable();
        all.dedup();
        if all.contains(&"match") { vec!["match"] } else { all }
    }

    /// The same as before?
    pub fn sum(&self) -> String {
        hex::encode(&Sha256::digest(serde_json::to_vec(self).unwrap_or_default())[..8])
    }
}

/// What does not work without this file of the rules, or the program.
fn lack(file: &str) -> &'static str {
    let name = file.rsplit('/').next().unwrap_or(file);
    match name {
        "buildingInfo.xml" | "jobInfo.xml" | "objectInfo.xml" | "SettlerValues.xml" => "match",
        "BuildingTrigger.xml" => "smoke",
        // (words are found by their names, and those are in it)
        "S4_Main.exe" => "words",
        _ if file.starts_with("Gfx/") => "settlers",
        // (Wusel has numbers of its own for what stands in these)
        _ => "numbers",
    }
}

/// Of the list: what it is, the sum if it has one, and the file.
fn known() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    KNOWN.lines().filter_map(|l| {
        let (kind, rest) = l.split_once(' ')?;
        if kind.starts_with("map") { Some((kind, "", rest)) } else { rest.split_once(' ').map(|(sum, file)| (kind, sum, file)) }
    })
}

/// Where a file lies, also in an archive of the Gold Edition.
fn place(root: &Path, file: &str) -> Option<PathBuf> {
    Some(install::resolve(&root.join(file))).filter(|p| p.is_file())
}

fn look(root: &Path, history: bool) -> Odd {
    let mut odd = Odd::default();
    let mut files: Vec<&str> = known().filter(|k| k.0 == "rule").map(|k| k.2).collect();
    files.dedup();
    for file in files {
        match place(root, file).map(std::fs::read) {
            Some(Ok(data)) => {
                let sum = hex::encode(Sha256::digest(&data));
                if !known().any(|k| (k.0, k.1, k.2) == ("rule", &sum, file)) {
                    odd.changed.push((file.into(), sum));
                }
            }
            // (somebody else has it open: no reason to say anything)
            Some(Err(e)) => log::debug!("{file}: {e}"),
            // (only the History Edition has this one)
            None if file.ends_with("SettlerValuesMp.xml") && !history => {}
            None => odd.missing.push(file.into()),
        }
    }
    if install::exe_path(root).is_none() {
        odd.missing.push("S4_Main.exe".into());
    }
    let maps = known().filter(|k| k.0 == "map" || history && k.0 == "map-he").map(|k| k.2);
    odd.maps = maps.filter(|m| place(root, m).is_none()).map(String::from).collect();
    odd
}

/// What was found the last time, as long as nobody has touched a file since.
#[derive(Serialize, Deserialize)]
struct Kept {
    state: String,
    odd: Odd,
}

/// The files as the system knows them: nothing is read for it.
fn state(root: &Path, history: bool) -> String {
    let mut sum = Sha256::new();
    sum.update(format!("{FORM}|{history}|{}", root.display()));
    for file in known().map(|k| install::resolve(&root.join(k.2))).chain(install::exe_path(root)) {
        let about = std::fs::metadata(&file).ok().map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos())));
        sum.update(format!("|{about:?}"));
    }
    hex::encode(sum.finalize())
}

/// Looks at the copy of Settlers IV that is read. Not for the thread that draws: it reads 3 MB the first time.
/// `None`: there is none.
pub fn look_at(root: &Path) -> Option<Odd> {
    look_with(root, &paths::user_dir().join("cache").join("genuine.json"))
}

fn look_with(root: &Path, kept: &Path) -> Option<Odd> {
    if !GameId::S4.is_in(root) {
        return None;
    }
    let begin = std::time::Instant::now();
    install::prepare_archives(root);
    let history = copies::look(GameId::S4, root.into()).edition == Edition::History;
    let state = state(root, history);
    let before = std::fs::read(kept).ok().and_then(|d| serde_json::from_slice::<Kept>(&d).ok()).filter(|k| k.state == state);
    let again = before.is_some();
    let odd = before.map_or_else(|| look(root, history), |k| k.odd);
    if !again
        && let Ok(text) = serde_json::to_vec(&Kept { state, odd: odd.clone() })
        && let Err(e) = kept.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| wusel_files::replace(kept, &text))
    {
        log::debug!("{}: {e}", kept.display());
    }
    log::info!("the files of Settlers IV: {} changed, {} missing, {} maps missing, after {:.0?}", odd.changed.len(), odd.missing.len(), odd.maps.len(), begin.elapsed());
    // (a report has these lines)
    odd.words().lines().for_each(|l| log::warn!("Settlers IV, {l}"));
    Some(odd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_can_be_read() {
        let kinds = |kind: &str| known().filter(|k| k.0 == kind).count();
        assert_eq!((kinds("rule"), kinds("map"), kinds("map-he")), (27, 170, 42));
        assert_eq!(known().count(), KNOWN.lines().count());
        assert!(known().filter(|k| !k.0.starts_with("map")).all(|k| k.1.len() == 64 && k.1.bytes().all(|b| b.is_ascii_hexdigit())));
    }

    /// Without it people would read that something is missing which works, or the other way round.
    #[test]
    fn what_is_lost_with_a_file() {
        let of = |files: &[&str]| Odd { missing: files.iter().map(|f| f.to_string()).collect(), ..Odd::default() }.lacks();
        assert_eq!(of(&["GameData/BuildingTrigger.xml"]), ["smoke"]);
        assert_eq!(of(&["Gfx/20.jil", "Gfx/21.gil", "S4_Main.exe", "Config/Magic.cfg"]), ["numbers", "settlers", "words"]);
        assert_eq!(of(&["GameData/BuildingTrigger.xml", "GameData/objectInfo.xml"]), ["match"]);
        assert!(of(&[]).is_empty());
    }

    /// A copy of what is looked at, with the player's own files, changed step by step.
    #[test]
    fn a_whole_edition_and_a_changed_one() {
        let Some(root) = wusel_match::files::folder(GameId::S4) else { return };
        let d = std::env::temp_dir().join(format!("wusel-genuine-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&d);
        let kept = d.join("kept.json");
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(look_with(&root, &kept), Some(Odd::default()), "nothing to say about {}", root.display());
        install::prepare_archives(&root);
        let history = copies::look(GameId::S4, root.clone()).edition == Edition::History;
        let copy = d.join("game");
        for (kind, _, file) in known() {
            let Some(from) = place(&root, file) else { continue };
            let to = copy.join(file);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            // (of a map only the name counts)
            if kind == "rule" { _ = std::fs::write(&to, std::fs::read(from).unwrap()) } else { std::fs::write(&to, "x").unwrap() }
        }
        std::fs::write(copy.join("S4_Main.exe"), "any").unwrap();
        assert_eq!(look(&copy, history), Odd::default());
        std::fs::write(copy.join("Config/Magic.cfg"), "other").unwrap();
        std::fs::remove_file(copy.join("GameData/jobInfo.xml")).unwrap();
        let map = known().find(|k| k.0 == "map").unwrap().2;
        std::fs::remove_file(copy.join(map)).unwrap();
        let odd = look_with(&copy, &kept).unwrap();
        assert_eq!((odd.changed[0].0.as_str(), odd.changed.len(), odd.missing.clone(), odd.maps.clone()), ("Config/Magic.cfg", 1, vec!["GameData/jobInfo.xml".into()], vec![map.to_string()]));
        assert_eq!(odd.lacks(), ["match"]);
        let words = odd.words();
        assert!(words.contains("missing: GameData/jobInfo.xml") && words.contains(map) && !words.contains(&*d.display().to_string()), "{words}");
        // known from now on, until somebody touches a file
        assert_eq!(look_with(&copy, &kept).unwrap(), odd);
        std::fs::write(copy.join("Config/Magic.cfg"), "another one").unwrap();
        std::fs::write(copy.join(map), "x").unwrap();
        let now = look_with(&copy, &kept).unwrap();
        assert!(now.maps.is_empty() && now.sum() != odd.sum());
        _ = std::fs::remove_dir_all(&d);
    }
}
