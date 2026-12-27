// SPDX-License-Identifier: GPL-3.0-or-later

//! Whether the scripts of maps run: `map_scripts <minutes> <map or folder>…` plays every map that
//! has a script for so many minutes, nobody gives an order, and prints the mistakes of its script,
//! one line for each: map, minute, how often, what. With `WUSEL_PLAIN=1` scripts get the
//! original's words only.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use wusel_formats::map::MapFile;
use wusel_game::game::Game;
use wusel_game::rules::Rules;
use wusel_game::script::{GameSetup, ScriptOutput};

const TICKS_OF_A_MINUTE: u32 = 14 * 60;

fn maps(at: &Path, all: &mut Vec<PathBuf>) {
    if at.is_dir() {
        let there = std::fs::read_dir(at).into_iter().flatten().flatten();
        there.for_each(|f| maps(&f.path(), all));
    } else if at.extension().is_some_and(|e| e.eq_ignore_ascii_case("map")) {
        all.push(at.to_owned());
    }
}

/// The mistakes and the minute of their first time; `None`: the map has no script.
fn play(path: &Path, dir: &Path, rules: &Arc<Rules>, minutes: u32) -> Result<Option<BTreeMap<String, (u32, u32)>>, String> {
    let map = MapFile::open(path).map_err(|e| e.to_string())?;
    let mut setup = GameSetup::for_map_path(&map, path, dir);
    if setup.script.is_none() {
        return Ok(None);
    }
    setup.united = std::env::var_os("WUSEL_PLAIN").is_none();
    let mut g = Game::from_map_with(&map, rules.clone(), setup).map_err(|e| e.to_string())?;
    let mut all = BTreeMap::new();
    for _ in 0..minutes * TICKS_OF_A_MINUTE {
        g.step(&[]);
        let now = g.tick / TICKS_OF_A_MINUTE;
        for told in g.script.outbox.drain(..) {
            if let ScriptOutput::Error(what) = told {
                all.entry(what).or_insert((now, 0)).1 += 1;
            }
        }
    }
    Ok(Some(all))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let minutes = args.next().and_then(|n| n.parse().ok()).expect("map_scripts <minutes> <map or folder>…");
    let mut all = Vec::new();
    args.for_each(|a| maps(Path::new(&a), &mut all));
    all.sort();
    let dir = wusel_formats::install::find().expect("no game data");
    let rules = Arc::new(Rules::load(&dir, false).expect("rules"));
    for path in &all {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let played = std::panic::catch_unwind(|| play(path, &dir, &rules, minutes));
        match played {
            Ok(Ok(None)) => {}
            Ok(Ok(Some(bad))) if bad.is_empty() => println!("{name}: good"),
            Ok(Ok(Some(bad))) => bad.iter().for_each(|(what, (first, times))| println!("{name}: minute {first}, {times}×: {what}")),
            Ok(Err(e)) => println!("{name}: not played: {e}"),
            Err(_) => println!("{name}: ABORTED"),
        }
    }
}
