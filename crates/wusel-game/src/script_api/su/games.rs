// SPDX-License-Identifier: GPL-3.0-or-later
// Names, arguments and answers: the script library of the Settlers United plugin, MIT,
// Copyright (c) 2021 Settlers United.

//! `SU.Game`, `SU.Time`, `SU.Effects`, `SU.dbg`: players and teams, beds, messages and signals.

use super::*;
use crate::ids::house;
use crate::script::Told;

/// Ticks of a second, as the game counts its time.
const SECOND: u32 = 14;

// ---------------------------------------------------------------- beds

/// Beds in the player's finished houses.
fn in_houses(g: &Game, p: i32) -> i32 {
    let of = |e: &crate::entity::Entity| {
        let Kind::Building(x) = &e.kind else { return 0 };
        let info = g.building_info(e.tribe, x.btype).filter(|i| x.site.is_none() && i.house_kind == house::RESIDENCE);
        info.map_or(0, |i| i.dummy.max(0))
    };
    g.entities.of(p as u8).filter(|e| e.alive && i32::from(e.owner) == p).map(of).sum()
}

fn all_beds(g: &Game, p: i32) -> i32 {
    g.players[p as usize - 1].beds.min(i32::MAX as u32) as i32
}

/// The beds without houses are never less than none.
fn keep_beds(g: &mut Game, p: i32, from_start: i32) {
    let all = in_houses(g, p).saturating_add(from_start.max(0));
    g.players[p as usize - 1].beds = all as u32;
}

pub(super) fn more_beds(g: &mut Game, p: i32, more: i32) {
    let now = (all_beds(g, p) - in_houses(g, p)).max(0);
    keep_beds(g, p, now.saturating_add(more));
}

/// `AddBeds(player, amount)`: beds as from the beginning, without a house; fewer with a minus.
pub(super) fn add_beds(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    if is_player(g, a.i(0)) {
        more_beds(g, a.i(0), a.i(1));
    }
    none()
}

pub(super) fn set_beds(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    if is_player(g, a.i(0)) {
        keep_beds(g, a.i(0), a.i(1));
    }
    none()
}

/// `GetBeds(player, which = 0)`: 0 all, 1 from the beginning, 2 those in houses.
pub(super) fn beds(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    let p = a.i(0);
    if !is_player(g, p) {
        return n(-1);
    }
    let (all, houses) = (all_beds(g, p), in_houses(g, p));
    n(match a.opt(1, 0) {
        0 => all,
        1 => (all - houses).max(0),
        2 => houses.min(all),
        _ => -1,
    })
}

// ---------------------------------------------------------------- the match

/// The map's name without its folder and ending.
pub(super) fn map_name(g: &mut Game, _: &mut Lua, _: &A) -> Vec<Value> {
    let name = g.script.setup.script_name.rsplit(['/', '\\']).next().unwrap_or_default();
    vec![Value::str(name.rsplit_once('.').map_or(name, |n| n.0))]
}

fn plays(g: &Game, p: i32) -> bool {
    is_player(g, p) && g.script.used(p)
}

/// The highest number of a team.
pub(super) fn teams(g: &mut Game, _: &mut Lua, _: &A) -> Vec<Value> {
    n((1..=g.players.len() as i32).filter(|&p| plays(g, p)).map(|p| g.alliance(p as u8).into()).max().unwrap_or(0))
}

fn members(g: &Game, team: i32) -> Vec<u8> {
    (1..=g.players.len() as u8).filter(|&p| plays(g, p.into()) && i32::from(g.alliance(p)) == team).collect()
}

/// `GetPlayersOfTeam(list, team)`
pub(super) fn players_of_team(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let (into, k) = a.list();
    let all = members(g, a.i(k));
    listed(l, into, all.into_iter().map(u32::from))
}

pub(super) fn team(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    n(if plays(g, a.i(0)) { g.alliance(a.i(0) as u8).into() } else { 0 })
}

pub(super) fn start(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    let at = is_player(g, a.i(0)).then(|| g.players[a.i(0) as usize - 1].start);
    at.map_or_else(|| both(-1, -1), |at| both(at.x, at.y))
}

pub(super) fn max_selection(g: &mut Game, _: &mut Lua, _: &A) -> Vec<Value> {
    n(g.max_group().min(10_000) as i32)
}

/// `KillPlayerEntities(player, loses = 0, buildings = 0, people = 0, goods = 0)`: buildings 1 as
/// if pulled down, 2 burn; people 1 who can be chosen, 2 everybody.
pub(super) fn kill_player(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    let p = a.i(0);
    if !is_player(g, p) {
        return none();
    }
    let (houses, people) = (a.opt(2, 0), a.opt(3, 0));
    if houses > 0 {
        for id in things::all_of(g, p as u8, things::BUILDING) {
            buildings::fell(g, id, houses, people > 0);
        }
    }
    if people > 0 {
        for id in things::all_of(g, p as u8, things::MOVING) {
            let can_be_chosen =
                |s: &crate::entity::Settler| crate::military::is_unit(s.stype) || crate::specialists::is_specialist(s.stype);
            if people > 1 || g.entities.settler(id).is_none_or(can_be_chosen) {
                things::vanish(g, id);
            }
        }
    }
    if a.opt(4, 0) != 0 {
        for id in things::all_of(g, p as u8, things::PILES) {
            things::vanish(g, id);
        }
    }
    if a.opt(1, 0) != 0 {
        g.mark_player_lost(p);
    }
    none()
}

// ---------------------------------------------------------------- messages and signals

/// (text, icon = 8, seconds = 120, x, y) from argument `k` on, for `to` (nobody named: everybody).
fn say(g: &mut Game, a: &A, k: usize, to: &[u8], place: Option<(i32, i32)>) {
    let Some(text) = a.s(k) else { return };
    let place = if a.is_num(k + 3) && a.is_num(k + 4) { Some((a.i(k + 3), a.i(k + 4))) } else { place };
    let told = Told { text, icon: a.opt(k + 1, 8), seconds: a.opt(k + 2, 120), place, to: to.to_vec() };
    g.script.outbox.push(ScriptOutput::Message(told));
}

/// `ShowTextMessage(text, icon = 8, seconds = 120, x, y)`
pub(super) fn message(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    say(g, a, 0, &[], None);
    none()
}

/// A place is shown to somebody; from argument `k` on stand either how long (twice: on the land
/// and on the small map) and a message, or the message alone.
fn point(g: &mut Game, a: &A, k: usize, to: &[u8]) -> Vec<Value> {
    let place = (a.i(0), a.i(1));
    if !valid_xy(g, place.0, place.1) {
        return none();
    }
    let seconds = a.opt(k, 15);
    g.script.outbox.push(ScriptOutput::Point { x: place.0, y: place.1, seconds, to: to.to_vec() });
    // (a text that is a number is a text here)
    let is_text = matches!(a.v(k), Value::Str(_));
    say(g, a, if is_text { k } else { k + 2 }, to, Some(place));
    none()
}

/// `Ping(x, y, seconds = 15, seconds on the small map, text, icon, seconds, x, y)` or
/// `Ping(x, y, text, icon, seconds, x, y)`
pub(super) fn ping(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    point(g, a, 2, &[])
}

pub(super) fn ping_player(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    if is_player(g, a.i(2)) { point(g, a, 3, &[a.i(2) as u8]) } else { none() }
}

fn point_team(g: &mut Game, a: &A, team: i32) -> Vec<Value> {
    let to = members(g, team);
    if to.is_empty() { none() } else { point(g, a, 3, &to) }
}

pub(super) fn ping_team(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    point_team(g, a, a.i(2))
}

pub(super) fn ping_team_of_player(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    if !is_player(g, a.i(2)) {
        return none();
    }
    let team = g.alliance(a.i(2) as u8);
    point_team(g, a, team.into())
}

/// `AddEffect(effect, x, y, delay, duration = 14, sound = none, heard everywhere = 0)`
pub(super) fn effect(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let sound = a.opt(5, -1);
    if a.opt(6, 0) != 0 {
        play_sound(g, l, &A(&[Value::Num(sound.into())]));
    }
    let sound = if a.opt(6, 0) != 0 { -1 } else { sound };
    add_effect(g, l, &A(&[a.v(0), Value::Num(sound.into()), a.v(1), a.v(2), a.v(3)]))
}

pub(super) fn trace(_: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    if let Some(t) = a.s(0) {
        log::info!("script: {t}");
    }
    none()
}

// ---------------------------------------------------------------- time

fn now(g: &Game) -> i32 {
    (g.tick / SECOND) as i32
}

/// Whole ones, or with what is left if the first argument is not 0.
fn parts(a: &A, seconds: i32, of: i32) -> Vec<Value> {
    if a.opt(0, 0) != 0 { vec![Value::Num(f64::from(seconds) / f64::from(of))] } else { n(seconds / of) }
}

pub(super) fn clock_hours(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    parts(a, now(g), 3600)
}

/// Of this hour.
pub(super) fn clock_minutes(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    parts(a, now(g) % 3600, 60)
}

/// Of this minute.
pub(super) fn clock_seconds(g: &mut Game, _: &mut Lua, _: &A) -> Vec<Value> {
    n(now(g) % 60)
}

pub(super) fn hours(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    parts(a, now(g), 3600)
}

pub(super) fn minutes(g: &mut Game, _: &mut Lua, a: &A) -> Vec<Value> {
    parts(a, now(g), 60)
}

pub(super) fn seconds(g: &mut Game, _: &mut Lua, _: &A) -> Vec<Value> {
    n(now(g))
}

pub(super) fn ticks(g: &mut Game, _: &mut Lua, _: &A) -> Vec<Value> {
    n(g.tick as i32)
}

/// Lua's `date(form = "%c")`, in English: the clock of the host when the match began, and what has
/// been played since. So it is the same on every machine, and in a match that is seen again.
pub(super) fn date(g: &mut Game, l: &mut Lua, a: &A) -> Vec<Value> {
    let su = l.get_global("SU");
    let clock = l.get_field(&su, CLOCK).to_num().unwrap_or(0.0) as i64;
    let form = match a.v(0) {
        Value::Nil => "%c".into(),
        v => l.to_display(&v),
    };
    vec![Value::str(&written(clock + i64::from(now(g)), &form))]
}

/// Year, day of the year, month and day so many days after the first of January 1970. Only
/// the month begins at 0.
fn day_of(days: i64) -> (i64, i64, usize, i64) {
    let is_leap = |y: i64| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    // (400 years have the same number of days everywhere)
    let (mut year, mut left) = (1970 + 400 * days.div_euclid(146_097), days.rem_euclid(146_097));
    while left >= 365 + i64::from(is_leap(year)) {
        left -= 365 + i64::from(is_leap(year));
        year += 1;
    }
    let (of_year, mut month) = (left + 1, 0);
    for days in [31, 28 + i64::from(is_leap(year)), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if left < days {
            break;
        }
        left -= days;
        month += 1;
    }
    (year, of_year, month, left + 1)
}

fn written(clock: i64, form: &str) -> String {
    const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    const MONTHS: [&str; 12] =
        ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let (days, seconds) = (clock.div_euclid(86_400), clock.rem_euclid(86_400));
    let (year, of_year, month, day) = day_of(days);
    // (the first of January 1970 was a Thursday)
    let weekday = (days + 4).rem_euclid(7) as usize;
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let twelve = (hour + 11) % 12 + 1;
    let mut out = String::new();
    let mut all = form.chars();
    while let Some(c) = all.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let part: String = match all.next() {
            Some('a') => DAYS[weekday][..3].into(),
            Some('A') => DAYS[weekday].into(),
            Some('b') => MONTHS[month][..3].into(),
            Some('B') => MONTHS[month].into(),
            Some('c') => written(clock, "%m/%d/%y %H:%M:%S"),
            Some('d') => format!("{day:02}"),
            Some('H') => format!("{hour:02}"),
            Some('I') => format!("{twelve:02}"),
            Some('j') => format!("{of_year:03}"),
            Some('m') => format!("{:02}", month + 1),
            Some('M') => format!("{minute:02}"),
            Some('p') => (["AM", "PM"][usize::from(hour >= 12)]).into(),
            Some('S') => format!("{second:02}"),
            Some('w') => weekday.to_string(),
            Some('x') => written(clock, "%m/%d/%y"),
            Some('X') => written(clock, "%H:%M:%S"),
            Some('y') => format!("{:02}", year % 100),
            Some('Y') => year.to_string(),
            Some('%') => "%".into(),
            _ => String::new(),
        };
        out += &part;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_written() {
        assert_eq!(written(0, "%Y-%m-%d %H:%M:%S %a %j"), "1970-01-01 00:00:00 Thu 001");
        // (a leap day, and the last second of a year)
        assert_eq!(written(1_709_251_199, "%c, %A, %B, day %j, %I %p %w%%%"), "02/29/24 23:59:59, Thursday, February, day 060, 11 PM 4%");
        assert_eq!(written(1_798_761_599, "%d.%m.%Y %X %y"), "31.12.2026 23:59:59 26");
        assert_eq!((day_of(-1), day_of(-146_097)), ((1969, 365, 11, 31), (1570, 1, 0, 1)));
    }
}
