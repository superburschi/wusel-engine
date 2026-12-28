//! Missions that go wrong in the original (`Tweaks::small_repairs`): short scripts of our own under their names, on
//! any map, with the repairs and without them; they skip silently when the game data is not installed.

use std::sync::{Arc, OnceLock};
use wusel_formats::{install, map::MapFile};
use wusel_game::entity::Kind;
use wusel_game::game::{Game, Tweaks};
use wusel_game::script::{GameSetup, ScriptOutput};

fn rules() -> Arc<wusel_game::rules::Rules> {
    static R: OnceLock<Arc<wusel_game::rules::Rules>> = OnceLock::new();
    R.get_or_init(|| Arc::new(wusel_game::rules::Rules::load(&install::find().unwrap(), false).unwrap())).clone()
}

/// A match on Arena, one person against a computer player, with this script under that name.
fn mission(name: &str, script: &str, repairs: bool) -> Option<Game> {
    let map = MapFile::open(&install::find()?.join("Map/Multiplayer/Arena.map")).ok()?;
    let mut setup = GameSetup::from_map(&map);
    setup.script = Some(script.as_bytes().to_vec());
    setup.script_name = format!("Script/{name}.txt");
    setup.slots[0].kind = 1;
    setup.slots[1].kind = 2;
    setup.slots.iter_mut().skip(2).for_each(|s| (s.team, s.kind) = (0, 0));
    let mut g = Game::from_map_with(&map, rules(), setup).unwrap();
    g.tweaks = Tweaks { small_repairs: repairs, ..Tweaks::default() };
    // (the computer player only gets things here)
    g.script.ai_off = vec![true; g.script.ai_off.len()];
    Some(g)
}

fn run(g: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        g.step(&[]);
    }
    assert!(g.script.errors.is_empty(), "{:?}", g.script.errors);
}

fn soldiers(g: &Game, player: u8) -> usize {
    g.entities.of(player).filter(|e| e.alive && matches!(&e.kind, Kind::Settler(s) if wusel_game::military::is_unit(s.stype))).count()
}

/// Two swordsmen for player 2 with every fifth tick.
const WAVES: &str = "
function wave() Settlers.AddSettlers(PLACE, 2, Settlers.SWORDSMAN_01, 2) end
function new_game() request_event(wave, Events.FIVE_TICKS) end
function register_functions() reg_func(wave) end";

fn waves(name: &str, repairs: bool) -> Option<Game> {
    let at = mission(name, "", repairs)?.players[1].start;
    mission(name, &WAVES.replace("PLACE", &format!("{}, {}", at.x, at.y)), repairs)
}

#[test]
fn nobody_lands_for_the_beaten_once_it_is_won() {
    for (repairs, more) in [(false, true), (true, false)] {
        let Some(mut g) = waves("dark04", repairs) else { return };
        run(&mut g, 50);
        let before = soldiers(&g, 2);
        g.mark_player_lost(2);
        run(&mut g, 50);
        assert!(soldiers(&g, 2) > before, "the match goes on");
        g.team_won(g.alliance(1), None, None);
        let before = soldiers(&g, 2);
        run(&mut g, 50);
        assert_eq!(soldiers(&g, 2) > before, more, "repairs: {repairs}");
    }
}

#[test]
fn a_beaten_pirate_sends_no_ships_while_others_fight() {
    for (repairs, more) in [(false, true), (true, false)] {
        let Some(mut g) = waves("dark09", repairs) else { return };
        g.mark_player_lost(2);
        let before = soldiers(&g, 2);
        run(&mut g, 50);
        assert_eq!(soldiers(&g, 2) > before, more, "repairs: {repairs}");
    }
}

#[test]
fn no_crowds_on_a_spit_of_land() {
    let of = |repairs| {
        let mut g = waves("viking01", repairs)?;
        let before = soldiers(&g, 2);
        run(&mut g, 400);
        Some(soldiers(&g, 2) - before)
    };
    let (Some(as_it_was), Some(mended)) = (of(false), of(true)) else { return };
    assert!(as_it_was >= 150, "{as_it_was}");
    assert!((30..=62).contains(&mended), "{mended}");
}

#[test]
fn the_script_is_asked_whether_it_is_won() {
    let script = "function VictoryConditionCheck() Game.EnemyPlayersLost(1) Game.DefaultGameEndCheck() end";
    for (name, repairs, won) in [("Bahlum-Kuk", false, false), ("Bahlum-Kuk", true, true), ("AO_trojan08", true, false)] {
        let Some(mut g) = mission(name, script, repairs) else { return };
        run(&mut g, 200);
        assert_eq!(g.winner().is_some(), won, "{name}, repairs: {repairs}");
    }
}

#[test]
fn the_land_is_known_when_nobody_is_left_on_it() {
    let script = "
function check() if Game.IsAlmostAllLandExplored() == 1 then Game.ShowText('SEEN') end end
function new_game() request_event(check, Events.FIVE_TICKS) end
function register_functions() reg_func(check) end";
    for (repairs, beaten, seen) in [(false, true, false), (true, false, false), (true, true, true)] {
        let Some(mut g) = mission("MD_viking2", script, repairs) else { return };
        if beaten {
            g.mark_player_lost(2);
        }
        run(&mut g, 20);
        let said = g.script.outbox.iter().any(|o| format!("{o:?}").contains("SEEN"));
        assert_eq!(said, seen, "repairs: {repairs}, beaten: {beaten}");
    }
}

#[test]
fn whoever_belongs_to_the_story_is_not_in_the_statistics() {
    for (name, repairs, hidden) in [("dark08", false, 0), ("dark08", true, 1), ("MD_roman2", true, 1), ("dark04", true, 0)] {
        let Some(mut g) = mission(name, "function new_game() end", repairs) else { return };
        run(&mut g, 5);
        assert_eq!(g.script.hidden_in_statistic, hidden, "{name}, repairs: {repairs}");
    }
}

#[test]
fn the_places_of_the_mission_are_marked() {
    for (repairs, marked) in [(false, false), (true, true)] {
        let Some(mut g) = mission("MD_roman2", "function new_game() end", repairs) else { return };
        run(&mut g, 40);
        let kinds: std::collections::BTreeSet<i32> = g.script.outbox.iter().filter_map(|o| if let ScriptOutput::Effect { effect, .. } = o { Some(*effect) } else { None }).collect();
        // (the second place lies outside of this small map)
        assert_eq!(!kinds.is_empty(), marked, "{kinds:?}");
    }
}

/// On the mission's own map with its own script.
#[test]
fn the_horse_is_ready_when_it_is_won() {
    let at = wusel_game::grid::Pos::new(438, 555);
    for (repairs, horse) in [(false, 117), (true, 118)] {
        let Some(dir) = install::find() else { return };
        let path = dir.join("Map/Campaign/AO_roman3.map");
        let Ok(map) = MapFile::open(&path) else { return };
        let mut g = Game::from_map_path(&map, &path, rules()).unwrap();
        g.tweaks.small_repairs = repairs;
        g.step(&[]);
        assert_eq!(g.world.deco[g.world.idx(at)], 117);
        g.team_won(g.alliance(1), None, None);
        assert_eq!(g.world.deco[g.world.idx(at)], horse, "repairs: {repairs}");
    }
}
