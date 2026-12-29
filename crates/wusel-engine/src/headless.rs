// SPDX-License-Identifier: GPL-3.0-or-later

//! `--play <minutes>`: a match of computer players without a window, as fast as this machine can, for
//! whoever wants to know how they do in many of them. It ends when only one side is left. No
//! graphics card, no screen and no sound are needed. `AGENTS.md` says how to use it.

use crate::online::HostMap;
use crate::replay::{FileStore, Recorder};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use wusel_match::Match;
use wusel_match::ai::{Computer, Crew};
use wusel_match::chronicle::Number;
use wusel_match::setup::Setup;

/// What the command line asks for.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Wanted {
    /// The most minutes of the match's own time.
    pub minutes: u32,
    /// "2": the usual ones at this level. "1:3,2:lazy:1": places with a level, or with somebody and a
    /// level; the usual ones on all other places. Nothing: the usual ones at their middle level.
    pub computers: Option<String>,
    /// Another number, another match; the same one gives the same match on every machine.
    pub seed: u64,
    /// The recording goes into this file.
    pub record: Option<PathBuf>,
    /// The statistics go into this file ("-": they are printed).
    pub statistics: Option<PathBuf>,
}

impl Wanted {
    /// Takes `arg` if it is one of these: true if it was.
    pub fn take(wanted: &mut Option<Wanted>, arg: &str, mut next: impl FnMut() -> Option<String>) -> Result<bool> {
        let own = ["--play", "--computers", "--seed", "--record", "--statistics"];
        if !own.contains(&arg) {
            return Ok(false);
        }
        let value = next().with_context(|| format!("{arg} needs a value"))?;
        let number = || value.parse::<u64>().with_context(|| format!("{arg} {value}: no number"));
        if arg == "--play" {
            let minutes = u32::try_from(number()?.clamp(1, 6000))?;
            *wanted = Some(Wanted { minutes, seed: 1, ..Wanted::default() });
            return Ok(true);
        }
        let w = wanted.as_mut().with_context(|| format!("{arg} belongs behind --play <minutes>"))?;
        match arg {
            "--computers" => w.computers = Some(value),
            "--seed" => w.seed = number()?,
            "--record" => w.record = Some(value.into()),
            _ => w.statistics = Some(value.into()),
        }
        Ok(true)
    }
}

/// A computer player on every place. What cannot be is an error: nobody wants the numbers of
/// another match than they asked for.
fn invite(setup: &mut Setup, wanted: Option<&str>) -> Result<()> {
    let level_for_all = wanted.and_then(|w| w.trim().parse::<u8>().ok());
    if let Some(list) = wanted.filter(|_| level_for_all.is_none()) {
        for seat in list.split(',') {
            let parts: Vec<&str> = seat.trim().split(':').collect();
            let number = |at: usize| parts.get(at).and_then(|n: &&str| n.parse::<u8>().ok());
            let named = match (parts.len(), number(0), number(parts.len() - 1)) {
                (2, Some(place), Some(level)) => setup.usual_computer(place).map(|c| (place, Computer::new(&c.ai, level))),
                (3, Some(place), Some(level)) => Some((place, Computer::new(parts[1], level))),
                _ => None,
            };
            let (place, computer) = named.with_context(|| format!("--computers: {seat}?"))?;
            ensure!(setup.set_computer(place, Some(computer)), "--computers: {seat} cannot play here");
        }
    }
    for place in 1..=setup.places.len() as u8 {
        // (who opened the map sits somewhere too, and a mission says who else is in it)
        let known = setup.place(place).is_none_or(|p| p.computer.is_some() || (setup.campaign && p.closed));
        if known {
            continue;
        }
        let Some(usual) = setup.usual_computer(place) else { continue };
        let computer = level_for_all.map_or(usual.clone(), |level| Computer::new(&usual.ai, level));
        ensure!(setup.set_computer(place, Some(computer)), "--computers: level {} does not exist for place {place}", level_for_all.unwrap_or(0));
    }
    ensure!(!setup.players().is_empty(), "no computer player can play on this map");
    Ok(())
}

/// The match with a computer player on every place.
fn begin(map: &Path, wanted: &Wanted) -> Result<(Match, HostMap)> {
    let map = HostMap::open(map)?;
    let mut setup = map.setup("")?;
    invite(&mut setup, wanted.computers.as_deref())?;
    let mut m = map.begin_with(&setup, wanted.seed)?;
    // (a mission of Settlers IV only knows its own opponents, and waits for a person)
    for place in setup.players() {
        let computer = setup.place(place).and_then(|p| p.computer.clone());
        if m.plays(place) && m.computer(place).is_none() && computer.is_some() {
            m.set_computer(place, computer);
        }
    }
    let idle: Vec<u8> = (1..=m.players()).filter(|p| m.plays(*p) && m.computer(*p).is_none()).collect();
    if !idle.is_empty() {
        log::warn!("nobody plays for {idle:?} on this map: no computer player can");
    }
    Ok((m, map))
}

/// Who is still in it.
fn left(m: &Match) -> Vec<u8> {
    (1..=m.players()).filter(|p| m.plays(*p) && !m.defeated(*p)).collect()
}

/// Whether some of these are against each other.
fn is_open(m: &Match, players: &[u8]) -> bool {
    players.iter().any(|a| players.iter().any(|b| !m.are_allies(*a, *b)))
}

pub fn play(map: &Path, wanted: &Wanted) -> Result<()> {
    let (mut m, map) = begin(map, wanted)?;
    crate::owned::check(&m)?;
    let recording = wanted.record.as_deref().map(|to| Recording::begin(&m, &map, to)).transpose()?;
    let (mut recording, mut crew, mut orders) = (recording, Crew::default(), Vec::new());
    let ticks = wanted.minutes * 60 * 1000 / m.tick_ms();
    let (begun, against) = (Instant::now(), is_open(&m, &left(&m)));
    let mut said = begun;
    while m.tick() < ticks {
        m.step(&orders);
        if let Some(r) = &mut recording {
            r.recorder.tick(&orders, &m);
        }
        orders = crew.think(&m);
        if m.tick().is_multiple_of(64) {
            if against && (!is_open(&m, &left(&m)) || (1..=m.players()).any(|p| m.won(p))) {
                break;
            }
            if said.elapsed() > Duration::from_secs(5) {
                said = Instant::now();
                log::info!("minute {} of {}, after {:.0} s", m.seconds() / 60, wanted.minutes, begun.elapsed().as_secs_f32());
            }
        }
    }
    if let Some(r) = recording {
        r.end()?;
    }
    let all = statistics(&m, &map.title, wanted.seed, begun.elapsed());
    match wanted.statistics.as_deref() {
        Some(file) if file != Path::new("-") => {
            std::fs::write(file, serde_json::to_vec_pretty(&all)?).with_context(|| file.display().to_string())?;
        }
        Some(_) => println!("{all:#}"),
        None => {}
    }
    let who = |p: u8| format!("{p} {}", m.computer(p).map_or_else(String::new, |c| format!("({} {})", c.name, c.level)));
    let still: Vec<String> = left(&m).into_iter().map(who).collect();
    eprintln!("{}: {} minutes in {:.1} s, still there: {}", map.title, (m.seconds() + 30) / 60, begun.elapsed().as_secs_f32(), still.join(", "));
    Ok(())
}

/// The names of the numbers in the file. For ever: people read them with programs of their own.
const NAMES: [(&str, Number); Number::ALL.len()] = [
    ("land", Number::Land),
    ("buildings", Number::Buildings),
    ("settlers", Number::Settlers),
    ("soldiers", Number::Soldiers),
    ("goods", Number::Goods),
    ("gold", Number::Gold),
    ("beaten", Number::Beaten),
    ("strength", Number::Strength),
    ("weapons", Number::Weapons),
    ("lost", Number::Lost),
    ("army", Number::Army),
];

fn statistics(m: &Match, title: &str, seed: u64, took: Duration) -> Value {
    let samples = m.samples();
    let player = |p: u8| {
        let now = samples.get(usize::from(p) - 1).copied().unwrap_or_default();
        let numbers: serde_json::Map<_, _> = NAMES.iter().map(|(name, n)| ((*name).to_owned(), json!(now[*n as usize]))).collect();
        let curves: serde_json::Map<_, _> =
            NAMES.iter().map(|(name, n)| ((*name).to_owned(), json!(m.chronicle().curve(p, *n).collect::<Vec<_>>()))).collect();
        let computer = m.computer(p).map(|c| json!({ "id": c.ai, "name": c.name, "level": c.level }));
        let friends: Vec<u8> = (1..=m.players()).filter(|q| *q != p && m.are_allies(p, *q)).collect();
        json!({
            "player": p, "tribe": m.tribe(p), "computer": computer, "friends": friends,
            "defeated": m.defeated(p), "won": m.won(p), "end": numbers, "minutes": curves,
        })
    };
    json!({
        "version": env!("CARGO_PKG_VERSION"), "map": title, "games": m.games(), "seed": seed,
        "seconds": m.seconds(), "ticks": m.tick(), "hash": format!("{:016x}", m.state_hash()),
        "took_seconds": took.as_secs_f32(),
        "players": (1..=m.players()).filter(|p| m.plays(*p)).map(player).collect::<Vec<_>>(),
    })
}

/// A recording that becomes one file with the name that was asked for.
struct Recording {
    recorder: Recorder,
    /// Beside that file, only for this one: a folder of recordings throws old ones away.
    folder: PathBuf,
    to: PathBuf,
}

impl Recording {
    fn begin(m: &Match, map: &HostMap, to: &Path) -> Result<Recording> {
        let mut name = to.file_name().context("--record needs the name of a file")?.to_owned();
        name.push(format!(".{}", std::process::id()));
        let folder = to.with_file_name(name);
        std::fs::create_dir(&folder).with_context(|| folder.display().to_string())?;
        let seats: Vec<_> = (1..=m.players()).filter(|p| m.plays(*p)).map(|p| (p, m.computer(p).map(|c| c.name), true)).collect();
        let store = FileStore { dir: folder.clone() };
        let recorder = Recorder::start_with(&store, m, false, map.texture_set().into(), &map.title, &seats, false)?;
        Ok(Recording { recorder, folder, to: to.to_owned() })
    }

    fn end(mut self) -> Result<()> {
        self.recorder.finish();
        std::fs::rename(&self.recorder.path, &self.to).with_context(|| self.to.display().to_string())?;
        // (it is empty now)
        std::fs::remove_dir(&self.folder).with_context(|| self.folder.display().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted(args: &[&str]) -> Result<Option<Wanted>> {
        let (mut out, mut it) = (None, args.iter().map(|a| (*a).to_owned()));
        while let Some(a) = it.next() {
            ensure!(Wanted::take(&mut out, &a, || it.next())?, "{a}");
        }
        Ok(out)
    }

    /// The same seed is the same match, the recording plays it again, and the numbers are there.
    #[test]
    fn a_match_nobody_sees() {
        crate::home::minds::install();
        let w = wanted(&["--play", "2", "--seed", "7", "--computers", "1"]).unwrap().unwrap();
        assert_eq!((w.minutes, w.seed), (2, 7));
        assert!(wanted(&["--seed", "7"]).is_err() && wanted(&["--play", "x"]).is_err() && wanted(&["--play"]).is_err());

        // (Settlers I makes its land without any files, but nobody plays a game that is not installed)
        let map = Path::new("8667715887436237-4.s1world");
        if wusel_match::files::folder(wusel_match::GameId::S1).is_none() {
            assert!(play(map, &w).is_err());
            return;
        }
        let folder = std::env::temp_dir().join(format!("wusel-headless-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let one = |n: u32, seed: u64| {
            let (record, statistics) = (folder.join(format!("{n}.replay")), folder.join(format!("{n}.json")));
            let w = Wanted { seed, record: Some(record.clone()), statistics: Some(statistics.clone()), ..w.clone() };
            play(map, &w).unwrap();
            let all: Value = serde_json::from_slice(&std::fs::read(statistics).unwrap()).unwrap();
            (all, record)
        };
        let ((a, film), (b, _), (c, _)) = (one(1, 7), one(2, 7), one(3, 8));
        assert_eq!(a["hash"], b["hash"]);
        assert_ne!(a["hash"], c["hash"]);
        let players = a["players"].as_array().unwrap();
        assert!(players.len() > 1 && players.iter().all(|p| p["computer"]["level"] == 1 && p["end"]["buildings"].as_u64() > Some(0)), "{players:?}");
        let mut viewer = crate::replay::Viewer::open(&film).unwrap();
        viewer.seek(u32::MAX);
        assert_eq!(viewer.desyncs(), 0);
        assert_eq!(u64::from(viewer.tick()), a["ticks"].as_u64().unwrap());
        // nothing but the files that were asked for
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 6);
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(play(map, &Wanted { computers: Some("1:nobody:1".into()), ..w }).is_err());
    }
}
