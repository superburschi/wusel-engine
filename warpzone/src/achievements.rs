//! Achievements (Warpzone kit): our own list (`[[achievements]]` in
//! `packaging/warpzone/wusel-engine.toml`, icons in `packaging/warpzone/achievements/`)
//! for the player who sits at this machine, on their own account, offline and
//! online: every machine of a network game sees the same simulation and
//! unlocks for its own seat only. Checked by the client between ticks, never
//! inside the simulation; a replay or a spectator's copy earns nothing.

use wusel_game::entity::Kind;
use wusel_game::game::Game;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;
use warpzone_kit::achievements::Achievements;

/// Every achievement, in the descriptor's order.
#[cfg(test)]
pub const IDS: &[&str] = &[
    "campaign-mission",
    "campaign-complete",
    "tutorial-done",
    "skirmish-win",
    "skirmish-hard",
    "online-win",
    "eco-builder",
    "eco-city",
    "eco-gold",
    "eco-magic",
    "mil-first-blood",
    "mil-warlord",
    "mil-tower",
    "mil-army",
];

/// What the running checks look at, for the player here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub buildings: u32,
    pub settlers: u32,
    pub soldiers: u32,
    pub kills: u32,
    pub towers: u32,
    pub gold: u32,
    pub spells: u32,
}

impl Counts {
    pub fn of(g: &Game, me: u8) -> Counts {
        let mut c = Counts::default();
        for e in g.entities.iter().filter(|e| e.alive && e.owner == me) {
            match &e.kind {
                Kind::Building(_) => c.buildings += 1,
                Kind::Settler(_) if g.unit(e.id).is_some() => c.soldiers += 1,
                Kind::Settler(_) => c.settlers += 1,
                _ => {}
            }
        }
        if let Some(m) = g.mil.players.get(me.wrapping_sub(1) as usize) {
            c.kills = m.kills;
            c.towers = m.towers_captured;
            c.spells = m.spell_casts.iter().sum();
        }
        if let Some(p) = g.players.get(me.wrapping_sub(1) as usize) {
            c.gold = p.produced.get(wusel_game::ids::good::GOLDBAR as usize).copied().unwrap_or(0);
        }
        c
    }

    /// The economy and military achievements these numbers earn.
    pub fn earned(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        let mut on = |cond: bool, id| {
            if cond {
                v.push(id)
            }
        };
        on(self.buildings >= 50, "eco-builder");
        on(self.settlers >= 500, "eco-city");
        on(self.gold >= 100, "eco-gold");
        on(self.spells >= 10, "eco-magic");
        on(self.kills >= 1, "mil-first-blood");
        on(self.kills >= 200, "mil-warlord");
        on(self.towers >= 1, "mil-tower");
        on(self.soldiers >= 100, "mil-army");
        v
    }
}

/// How a won game was played.
#[derive(Clone, Copy, Debug, Default)]
pub struct Win {
    /// A campaign mission: whether it was the campaign's last.
    pub campaign: Option<bool>,
    pub tutorial: bool,
    pub multiplayer: bool,
    /// Computer opponents, and whether one of them played hard.
    pub ai_opponents: bool,
    pub hard_ai: bool,
}

impl Win {
    pub fn earned(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        match self.campaign {
            Some(last) => {
                v.push("campaign-mission");
                if last {
                    v.push("campaign-complete");
                }
            }
            None if self.tutorial => v.push("tutorial-done"),
            None if self.multiplayer => v.push("online-win"),
            None if self.ai_opponents => {
                v.push("skirmish-win");
                if self.hard_ai {
                    v.push("skirmish-hard");
                }
            }
            None => {}
        }
        v
    }
}

/// Watches the game for the player here (one per scene).
#[derive(Default)]
pub struct Tracker {
    next_tick: u32,
    done: BTreeSet<&'static str>,
}

/// Game ticks between checks (about two seconds).
const EVERY: u32 = 30;

impl Tracker {
    /// After the simulation advanced: unlock what the numbers earn. Returns
    /// the names of those new on this account.
    pub fn check(&mut self, g: &Game, me: u8) -> Vec<String> {
        if g.tick < self.next_tick {
            return Vec::new();
        }
        self.next_tick = g.tick + EVERY;
        let ids: Vec<&'static str> = Counts::of(g, me).earned().into_iter().filter(|id| !self.done.contains(id)).collect();
        self.done.extend(ids.iter().copied());
        unlock(&ids)
    }
}

static HANDLE: OnceLock<Achievements> = OnceLock::new();

fn handle() -> &'static Achievements {
    HANDLE.get_or_init(|| Achievements::open(crate::wz::GAME_ID))
}

/// Unlock `ids` for this machine's player; the names of the new ones.
pub fn unlock(ids: &[&str]) -> Vec<String> {
    if ids.is_empty() || std::env::var_os("WUSEL_NO_ACHIEVEMENTS").is_some() {
        return Vec::new();
    }
    if !crate::contact::allowed() {
        write_down(ids);
        return Vec::new();
    }
    give(ids)
}

/// What was earned while there was no contact with Warpzone, by the account (empty: nobody had one
/// yet). They are given with the next contact, nothing of it leaves the machine before.
const EARNED: &str = "earned.json";

type Earned = BTreeMap<String, BTreeSet<String>>;

fn earned() -> Earned {
    std::fs::read(wusel_engine::paths::user_dir().join(EARNED)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn keep(all: &Earned) {
    let file = wusel_engine::paths::user_dir().join(EARNED);
    let done = if all.is_empty() { std::fs::remove_file(&file) } else { wusel_files::replace(&file, &serde_json::to_vec_pretty(all).unwrap_or_default()) };
    if let Err(e) = done {
        log::warn!("{EARNED}: {e}");
    }
}

fn whose() -> String {
    if crate::contact::opened() { crate::accounts::current() } else { String::new() }
}

fn write_down(ids: &[&str]) {
    let (mut all, who) = (earned(), whose());
    let of = all.entry(who).or_default();
    let before = of.len();
    of.extend(ids.iter().map(|i| i.to_string()));
    if of.len() != before {
        keep(&all);
    }
}

/// There is contact again, or for the first time.
pub fn catch_up() {
    let mut all = earned();
    let mut ids = all.remove("").unwrap_or_default();
    ids.extend(all.remove(&crate::accounts::current()).unwrap_or_default());
    if !ids.is_empty() {
        keep(&all);
        give(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    }
}

fn give(ids: &[&str]) -> Vec<String> {
    let account = crate::accounts::current();
    let mut new = Vec::new();
    for id in ids {
        match handle().unlock(&account, id) {
            Ok(true) => {
                log::info!("achievement unlocked: {id}");
                new.push(name(id));
            }
            Ok(false) => {}
            Err(e) => log::warn!("achievement {id}: {e}"),
        }
    }
    new
}

/// Our name of an achievement, in the interface language.
pub fn name(id: &str) -> String {
    wusel_engine::tr::text(&format!("ach-{id}"))
}

/// At quit: send what is waiting (briefly), if anything was opened.
pub fn shutdown() {
    if let Some(h) = HANDLE.get().filter(|_| crate::contact::allowed_in_a_crash()) {
        h.shutdown(std::time::Duration::from_secs(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds() {
        crate::test_platform();
        let c = Counts { buildings: 50, kills: 1, towers: 0, ..Default::default() };
        assert_eq!(c.earned(), vec!["eco-builder", "mil-first-blood"]);
        let w = Win { campaign: Some(true), ..Default::default() };
        assert_eq!(w.earned(), vec!["campaign-mission", "campaign-complete"]);
        let w = Win { ai_opponents: true, hard_ai: true, ..Default::default() };
        assert_eq!(w.earned(), vec!["skirmish-win", "skirmish-hard"]);
        let w = Win { multiplayer: true, ai_opponents: true, ..Default::default() };
        assert_eq!(w.earned(), vec!["online-win"]);
    }

    /// The descriptor lists exactly these, each with a name, a description
    /// and an icon next to it; every language has a name for each.
    #[test]
    fn descriptor_matches() {
        crate::test_platform();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../packaging/warpzone");
        let d: toml::Value = toml::from_str(&std::fs::read_to_string(dir.join("wusel-engine.toml")).unwrap()).unwrap();
        let list = d["achievements"].as_array().unwrap();
        let ids: Vec<&str> = list.iter().map(|a| a["id"].as_str().unwrap()).collect();
        assert_eq!(ids, IDS);
        for a in list {
            assert!(a["name"]["en"].is_str() && a["description"]["en"].is_str());
            let icon = a["icon"].as_str().unwrap();
            assert!(dir.join(icon).is_file(), "{icon}");
        }
        assert_eq!(d["features"]["achievements"].as_bool(), Some(true));
    }

    /// Unlocks go into the account's journal and out to the server
    /// (`WARPZONE_SERVER`, a local one with our descriptor): run by hand.
    #[test]
    #[ignore]
    fn unlock_reaches_the_server() {
        crate::test_platform();
        let home = std::env::temp_dir().join(format!("wusel-ach-{}", std::process::id()));
        let accounts = warpzone_core::accounts::Accounts::at(&home);
        // an account the server knows
        let mut t = warpzone_core::client::Client::new(accounts.client_config("primary", "wusel-engine", "test").unwrap()).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        'login: while std::time::Instant::now() < deadline {
            t.poll();
            while let Some(e) = t.next_event() {
                match e {
                    warpzone_core::client::Event::LoggedIn { account: None, .. } => t.register("achtest"),
                    warpzone_core::client::Event::LoggedIn { account: Some(_), .. } | warpzone_core::client::Event::Registered(_) => break 'login,
                    _ => {}
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let a = Achievements::with(accounts, &warpzone_core::server_url(), "wusel-engine");
        assert!(a.unlock("primary", "mil-first-blood").unwrap());
        assert!(!a.unlock("primary", "mil-first-blood").unwrap());
        a.set_muted(true);
        assert!(!a.unlock("primary", "mil-army").unwrap());
        assert_eq!(a.shutdown(std::time::Duration::from_secs(10)), 0, "not sent");
        let _ = std::fs::remove_dir_all(&home);
    }
}
