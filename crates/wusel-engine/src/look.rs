// SPDX-License-Identifier: GPL-3.0-or-later

//! With the debug view one can look at every other player: their land without fog, their panels
//! and numbers, and what a computer player plans. Whoever looks gives no orders meanwhile, and
//! comes back to where they were.
//!
//! That is for whoever plays alone, and for replays; in a match with others only if its rules allow
//! cheats and the program was started with `--debug`, and never in a ranked one. A match in which somebody has looked counts for
//! nothing outside itself ([`Trick::Look`]).

use crate::computers;
use crate::mil_view::MilView;
use crate::scene::Scene;
use crate::session::Session;
use wusel_match::cheats::Trick;
use wusel_match::chronicle::Number;
use wusel_match::{Match, Order};

/// Whether the people at this screen may look at others.
pub fn may(session: &Session) -> bool {
    match session {
        Session::Local { .. } | Session::Replay(_) => true,
        _ => with_others(session.running().cheats().is_rule(), session.is_ranked(), crate::options::started_with_debug()),
    }
}

/// Cheating in the match does nothing for it: it is for whoever has started with `--debug`, which
/// everybody reads at their name.
fn with_others(cheats: bool, ranked: bool, debug: bool) -> bool {
    cheats && !ranked && debug
}

/// Everybody who can be looked at. Of a replay that shows somebody already, too: without fog there
/// is more to see.
fn others(session: &Session) -> Vec<u8> {
    let m = session.running();
    let own = (!session.is_replay()).then(|| session.player());
    (1..=m.players()).filter(|p| m.plays(*p) && Some(*p) != own).collect()
}

/// Who comes after `now`, or before; `None`: the own view.
fn turn(others: &[u8], now: Option<u8>, back: bool) -> Option<u8> {
    let at = now.and_then(|p| others.iter().position(|o| *o == p)).map_or(0, |i| i + 1);
    let all = others.len() + 1;
    let to = if back { at + all - 1 } else { at + 1 } % all;
    to.checked_sub(1).map(|i| others[i])
}

/// The next one to look at, or the one before.
pub fn next(session: &Session, now: Option<u8>, back: bool) -> Option<u8> {
    turn(&others(session), now, back)
}

/// From now on the match counts for nothing: once, before somebody looks.
pub fn note(session: &mut Session) {
    if !session.is_replay() && !session.running().cheats().used() {
        session.command(session.player(), Order::Cheat(Trick::Look));
    }
}

fn name(session: &Session, player: u8) -> String {
    let m = session.running();
    match m.computer(player) {
        Some(c) => computers::name(&c),
        None => match session.player_names().remove(&player) {
            Some(name) => name,
            // (a match has no names of the people at this screen)
            None if !session.is_replay() && player == session.player() => crate::platform::get().player_name(),
            None => String::new(),
        },
    }
}

/// `Player 2: Anna`, and without a name only `Player 2`.
fn called(player: u8, name: &str) -> String {
    let number = player.to_string();
    if name.is_empty() { tr!("player-number", n = number.as_str()) } else { tr!("debug-look-at", player = number.as_str(), name = name) }
}

/// Whose view this is, for the strip of the debug view.
pub struct Whom {
    /// Number and colour; none for the whole map of a replay.
    pub plate: Option<(u8, [u8; 4])>,
    pub name: String,
    /// There are others to look at.
    pub turns: bool,
}

pub fn whom(session: &Session, now: Option<u8>) -> Whom {
    let m = session.running();
    let player = now.or((!session.is_replay()).then(|| session.player())).filter(|p| (1..=m.players()).contains(p));
    let turns = may(session) && !others(session).is_empty();
    let Some(player) = player else { return Whom { plate: None, name: tr!("replay-whole-map"), turns } };
    let [r, g, b] = crate::table::color(m, player);
    let name = called(player, name(session, player).trim());
    Whom { plate: Some((player, [r, g, b, 255])), name, turns }
}

/// What a building is called in the game's own texts, by its name in the rules.
pub type Names<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The names of the rules in a line, as people read them.
fn named(line: &str, names: Names) -> String {
    let is_name = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
    let mut out = String::new();
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        let end = rest.find(|c| !is_name(c)).unwrap_or(rest.len());
        if end == 0 {
            out.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        let word = &rest[..end];
        let name = if word.len() > 2 && c.is_ascii_uppercase() { names(word) } else { None };
        out.push_str(name.as_deref().unwrap_or(word));
        rest = &rest[end..];
    }
    out
}

/// A line of the computer player of Settlers IV ([`Match::own_plans`]) in the language of the people
/// here. What is not known stays as it is.
fn plan(line: &str, names: Names) -> String {
    let numbers = || line.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse::<i64>().ok()).collect::<Vec<_>>();
    if line.starts_with("squads: ")
        && let [_, home, _, defence, _, attack] = numbers()[..]
    {
        return tr!("debug-plan-squads", home = home, defence = defence, attack = attack);
    }
    if line.ends_with(" men on the way into towers")
        && let [men] = numbers()[..]
    {
        return tr!("debug-plan-towers", men = men);
    }
    if let Some(rest) = line.strip_prefix("attack: ")
        && let [.., _, all] = numbers()[..]
        && line.ends_with(" so far")
    {
        let state = match rest.split(',').next() {
            Some("sneaks up") => tr!("debug-attack-sneaks"),
            Some("on the way") => tr!("debug-attack-comes"),
            Some("fights") => tr!("debug-attack-fights"),
            _ => tr!("debug-attack-none"),
        };
        return tr!("debug-plan-attack", state = state.as_str(), all = all);
    }
    let heads: [(&str, fn() -> String); 8] = [
        ("base ", || tr!("debug-plan-base")),
        ("planned: ", || tr!("debug-plan-planned")),
        ("then: ", || tr!("debug-plan-then")),
        ("shall have: ", || tr!("debug-plan-wants")),
        ("no place for: ", || tr!("debug-plan-no-place")),
        ("wants more land: ", || tr!("debug-plan-land")),
        ("alarm: only ", || tr!("debug-plan-alarm")),
        ("looks for places: ", || tr!("debug-plan-looks")),
    ];
    match heads.iter().find_map(|(head, said)| Some((line.strip_prefix(head)?, said))) {
        Some((rest, said)) => format!("{} {}", said(), named(rest, names)),
        None => named(line, names),
    }
}

/// What there is to say about a player, and what a computer player has in mind.
pub fn about(session: &Session, player: u8, names: Names) -> [Vec<String>; 2] {
    let m = session.running();
    let mut lines = numbers(m, player);
    let sites = m.sites(player);
    if !sites.is_empty() {
        lines.push(tr!("debug-sites", sites = named(&sites.join(", "), names).as_str()));
    }
    let plans = match m.computer(player) {
        None => Vec::new(),
        Some(_) => {
            let mut plans: Vec<String> = m.own_plans(player).iter().map(|l| plan(l, names)).collect();
            match session.plans(player) {
                Some(more) => plans.extend(more),
                // (that of Settlers IV thinks everywhere)
                None if plans.is_empty() => plans.push(tr!("debug-plans-elsewhere")),
                None => {}
            }
            plans
        }
    };
    [lines, plans]
}

fn numbers(m: &Match, player: u8) -> Vec<String> {
    let samples = m.samples();
    let Some(s) = samples.get(usize::from(player).wrapping_sub(1)) else { return Vec::new() };
    let n = |number: Number| i64::from(s[number as usize]);
    vec![
        tr!("debug-player", land = n(Number::Land), buildings = n(Number::Buildings), settlers = n(Number::Settlers), soldiers = n(Number::Soldiers)),
        tr!("debug-player-made", goods = n(Number::Goods), gold = n(Number::Gold), beaten = n(Number::Beaten)),
    ]
}

/// What somebody comes back to who looks at another player in a match of Settlers IV.
pub struct Kept {
    player: u8,
    mil: MilView,
    sight: Option<crate::among::Sight>,
    center: [f32; 2],
}

impl Kept {
    /// Their fog goes on meanwhile.
    pub fn follower(&mut self) -> (u8, &mut MilView) {
        (self.player, &mut self.mil)
    }
}

impl Scene {
    /// Whose match this is, also while they look at another player.
    pub fn own_player(&self) -> u8 {
        self.looked.as_ref().map_or(self.player, |k| k.player)
    }

    /// The view and the fog of [`Self::own_player`].
    pub(crate) fn own_mil(&mut self) -> &mut MilView {
        match &mut self.looked {
            Some(k) => &mut k.mil,
            None => &mut self.mil,
        }
    }

    /// The player somebody looks at now.
    pub fn looks_at(&self) -> Option<u8> {
        match &self.session {
            Session::Replay(v) => v.open.then_some(v.view()),
            _ => self.looked.is_some().then_some(self.player),
        }
    }

    /// Several people at one screen have no room for this, and each other's secrets.
    pub fn may_look(&self) -> bool {
        self.company.is_empty() && may(&self.session)
    }

    /// Shows this player without fog; `None`: the own view again.
    pub fn look_at(&mut self, player: Option<u8>) {
        if let Session::Replay(v) = &mut self.session {
            v.look_at(player);
            return self.follow_view();
        }
        let player = player.filter(|p| *p != self.own_player() && self.session.running().plays(*p));
        if player.is_some() == self.looked.is_some() && player.is_none_or(|p| p == self.player) {
            return;
        }
        let Some(player) = player else { return self.look_back() };
        note(&mut self.session);
        let mut mil = MilView::new(self.session.game(), player);
        (mil.fog, mil.fog_on) = (None, false);
        let (own, before) = (self.player, std::mem::replace(&mut self.mil, mil));
        if self.looked.is_none() {
            self.looked = Some(Kept { player: own, mil: before, sight: self.sight.take(), center: self.camera.center });
        }
        self.show_as(player);
        if let Some(start) = self.game().players.get(usize::from(player) - 1).map(|p| p.start) {
            self.center_on(start);
        }
    }

    fn look_back(&mut self) {
        let Some(k) = self.looked.take() else { return };
        (self.mil, self.sight) = (k.mil, k.sight);
        // (what was to be heard then)
        self.mil.sounds.clear();
        self.show_as(k.player);
        self.leave_place();
        self.camera.center = k.center;
    }

    fn show_as(&mut self, player: u8) {
        self.player = player;
        self.clear_selection();
        self.converting.clear();
        self.ui.selected_building = None;
        self.world_version = u64::MAX;
        self.dress();
    }

    /// The panels are those of the player whose view this is.
    pub(crate) fn dress(&mut self) {
        let game = self.session.game();
        // (the people of another game have their panels on a table of their own)
        if game.is_guest(self.player) {
            return;
        }
        let dress = wusel_formats::install::find().map(|data| self.ui.of_tribe(&data, game.tribe_of(self.player), game.rules().names()));
        if let Some(Err(e)) = dress {
            log::warn!("the panels of player {}: {e:#}", self.player);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_are_read_by_people() {
        let names = |word: &str| (word == "SAWMILL").then(|| "Saw mill".to_owned());
        assert_eq!(named("SAWMILL 2 (12, 14), TOWN_3 1 (3, 4) …", &names), "Saw mill 2 (12, 14), TOWN_3 1 (3, 4) …");
        crate::tr::SPOKEN.set(Some("en"));
        assert_eq!(plan("planned: SAWMILL 1 (3, 4)", &names), format!("{} Saw mill 1 (3, 4)", tr!("debug-plan-planned")));
        let squads = plan("squads: at home 1 (4 men), defence 2 (10 men), attack 0 (0 men)", &names);
        assert!(squads.contains("10") && squads.contains('4') && !squads.contains("squads:"), "{squads}");
        assert!(plan("attack: fights, player 3 at (4, 5), chance 1310, 7 so far", &names).contains('7'));
        assert_eq!(plan("something new", &names), "something new");
    }

    #[test]
    fn with_others_only_who_started_with_debug() {
        assert!(with_others(true, false, true));
        assert!(!with_others(true, false, false), "allowed cheats are not enough");
        assert!(!with_others(false, false, true) && !with_others(true, true, true));
    }

    #[test]
    fn who_has_no_name_has_a_number() {
        crate::tr::SPOKEN.set(Some("en"));
        assert_eq!(called(2, "Anna"), "Player 2: Anna");
        assert_eq!(called(2, ""), "Player 2");
    }

    #[test]
    fn everybody_has_a_turn() {
        let others = [2, 3, 7];
        let mut now = None;
        let mut seen = Vec::new();
        for _ in 0..5 {
            now = turn(&others, now, false);
            seen.push(now);
        }
        assert_eq!(seen, [Some(2), Some(3), Some(7), None, Some(2)]);
        assert_eq!(turn(&others, None, true), Some(7));
        assert_eq!(turn(&others, Some(2), true), None);
        assert_eq!(turn(&[], None, false), None);
        // somebody who does not play any more
        assert_eq!(turn(&others, Some(5), false), Some(2));
    }
}
