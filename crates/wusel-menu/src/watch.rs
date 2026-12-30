// SPDX-License-Identifier: GPL-3.0-or-later

//! The bar of whoever watches a replay or a running match: at the upper edge of the page over the
//! land ([`crate::land`]), as small as it can be.
//!
//! Slots: `play` (buttons with signs or words; the `place` of one says how wide it is at least),
//! `pace` (how fast it goes, apart from those), `whose` (people to look at: each a number in their
//! colour, or a sign), `more` (apart from all of them), `time` (the line of time) and below it `state`
//! (the time that has passed of how much, and what is going on), `seats` (a list to choose from) under
//! the page's title, `news` (what others have just done). `menu`: a few things to do, on a plate of
//! their own below the right end. `fold`: only a small handle that opens the rest. `resume`: who
//! plays which settlement from here on, a table in a window of its own, with `choices` (Options: the lists that
//! open in it, each in place of the cell that has its id) and `foot` (the way back at the
//! left, what goes on at the right) and nothing of the bar. `above`: nothing to see; the `place` of its item says how high what stands above the bar is, in units.

use crate::land::{bar_plate, button_side, holds, line, named, sign_button, under_lines};
use wusel_ui::{
    node::*,
    page::*,
    screen::Room,
    theme::{Plate, Role, Theme},
};

/// Between two buttons, and between two groups of them.
const NEAR: f32 = 4.0;
const APART: f32 = 22.0;

/// Every line of the bar takes much of the land here: a handheld, a television with its margins, a narrow screen.
fn is_small(room: &Room) -> bool {
    room.h < 1040.0 || room.w < 1500.0
}

/// Its number in its colour, who has it, and below that how it is doing.
fn settlement(r: &Person) -> Node {
    let (mut plate, mut words) = (Vec::new(), Vec::new());
    for c in &r.cells {
        match c {
            Cell::Place { number, color } => plate.push(disc(*color, *number)),
            Cell::Name(n) => words.push(label(n).lines(2)),
            Cell::Note(n) => words.push(note(n).lines(2)),
            _ => {}
        }
    }
    plate.push(column(words).gap(0.0).wide());
    press(r.id, row(plate).gap(12.0).align(Align::Center, Align::Start)).plate(Plate::Row).chosen(r.seat.is_some())
}

/// Only the number in its colour, or a sign: the rest is its help.
pub(crate) fn face(r: &Person, room: &Room) -> Node {
    let (mut kids, mut words) = (Vec::new(), Vec::new());
    for c in &r.cells {
        match c {
            Cell::Place { number, color } => kids.push(disc(*color, *number)),
            Cell::Sign(s) => kids.push(sign(*s, 38.0)),
            Cell::Name(n) | Cell::Note(n) if !n.is_empty() => words.push(n.to_string()),
            _ => {}
        }
    }
    let (w, h) = button_side(room);
    let n = press(r.id, row(kids).align(Align::Center, Align::Center)).plate(Plate::Tab).least(w, h).pad(-4.0, 0.0);
    n.chosen(r.seat.is_some()).help(&words.join(" · "))
}

/// The buttons of a slot.
fn items<'a>(page: &'a Page, slot: &str) -> &'a [Item] {
    if let Some(Body::Items(l)) = page.part(slot) { &l.items } else { &[] }
}

/// About how wide they are in one line. (Some have words and no sign.)
fn width(all: &[Item], room: &Room) -> f32 {
    // (long names have small letters most of the time)
    let words = |s: &str| s.chars().enumerate().map(|(n, c)| if c > '\u{2e7f}' { 27.0 } else if n < 10 { 14.0 } else { 12.5 }).sum::<f32>();
    let one = |i: &Item| {
        let shown = if i.pic.is_none() && i.sign.is_none() { words(&i.name) } else { 38.0 };
        let badge = if i.badge.is_empty() { 0.0 } else { words(&i.badge) + 6.0 };
        (shown + badge + 36.0).max(button_side(room).0) + NEAR
    };
    all.iter().map(one).sum()
}

/// Who has a button: everybody, but where the screen is low (or its letters are very large) only as
/// many as one line has room for, and always those who are looked at. The button for the next view
/// leads to the others.
fn shown<'a>(people: &'a People, room: &Room, per_line: usize) -> Vec<&'a Person> {
    let most = if room.h < 600.0 { per_line } else { usize::MAX };
    if people.rows.len() <= most {
        return people.rows.iter().collect();
    }
    let mut others = most.saturating_sub(people.rows.iter().filter(|r| r.seat.is_some()).count());
    let mut fits = || {
        let one = others > 0;
        others = others.saturating_sub(1);
        one
    };
    people.rows.iter().filter(|r| r.seat.is_some() || fits()).collect()
}

/// The buttons: in one line, or the people to look at in lines of their own; or beside the line of time (the
/// second part), where the screen is low and they are few.
fn buttons(page: &Page, room: &Room, most: f32) -> (Vec<Node>, Option<Node>) {
    let one = |i: &Item| {
        let n = sign_button(i, false, room);
        if let Some((w, _)) = i.place { n.least(w.max(button_side(room).0), button_side(room).1) } else { n }
    };
    let nodes = |slot: &str| items(page, slot).iter().map(one).collect::<Vec<_>>();
    let (mut play, pace, mut more) = (nodes("play"), nodes("pace"), nodes("more"));
    let (play_wide, pace_wide) = (width(items(page, "play"), room), width(items(page, "pace"), room));
    let mut more_wide = width(items(page, "more"), room);
    if !pace.is_empty() {
        // (how fast it goes stands with the rest where there is a second line)
        more_wide += pace_wide + APART;
        let rest = (!more.is_empty()).then(|| row(more).gap(NEAR));
        more = std::iter::once(row(pace).gap(NEAR)).chain(rest).collect();
    }
    let near = if pace_wide > 0.0 { APART } else { NEAR };
    // (a number in its colour, and the plate around it)
    let one = button_side(room).0.max(80.0) + NEAR;
    // (where somebody touches it, a line has as many as fit)
    let per_line = ((most / one) as usize).max(1);
    let mut whose: Vec<Node> = match page.part("whose") {
        Some(Body::People(p)) => shown(p, room, per_line).into_iter().map(|r| face(r, room)).collect(),
        _ => Vec::new(),
    };
    let wide = |n: usize| n as f32 * one;
    let group = |kids: Vec<Node>| row(kids).gap(NEAR);
    // (every line takes land away there: people have what room is left beside the buttons)
    let low = is_small(room) && page.part("time").is_some();
    let beside = |used: f32, people: usize| {
        let n = ((most - used - 2.0 * APART) / one).max(0.0) as usize;
        if n >= people { people } else if low { n } else { 0 }
    };
    let mut first = Vec::new();
    let mut lines = Vec::new();
    let fits = play_wide + wide(whose.len()) + more_wide + 2.0 * APART < most;
    let mut below = Vec::new();
    let mut last = play_wide;
    if play_wide > most {
        let rest = play.split_off(play.len().div_ceil(2));
        lines.push(group(std::mem::replace(&mut play, rest)).align(Align::Center, Align::Center));
        last /= 2.0;
    }
    if last + APART + more_wide > most && !play.is_empty() && !more.is_empty() {
        let mut line = vec![group(std::mem::take(&mut play))];
        // (they have room there, and need no line of their own)
        let n = beside(last, whose.len());
        if n > 0 {
            let rest = whose.split_off(n);
            line.push(group(std::mem::replace(&mut whose, rest)));
        }
        lines.push(row(line).gap(APART).align(Align::Center, Align::Center));
    }
    if !play.is_empty() {
        first.push(group(play));
    }
    if !whose.is_empty() {
        if fits { first.push(group(whose)) } else { below = whose }
    }
    if !more.is_empty() {
        first.push(row(more).gap(near).align(Align::Center, Align::Center));
        let n = if low && first.len() == 1 { beside(more_wide, below.len()) } else { 0 };
        if n > 0 {
            let rest = below.split_off(n);
            first.push(group(std::mem::replace(&mut below, rest)));
        }
    }
    if !first.is_empty() {
        lines.push(row(first).gap(APART).align(Align::Center, Align::Center));
    }
    while !below.is_empty() {
        if low && !room.touch && wide(below.len()) < most * 0.4 {
            return (lines, Some(group(below)));
        }
        let rest = below.split_off(per_line.min(below.len()));
        lines.push(group(std::mem::replace(&mut below, rest)).align(Align::Center, Align::Center));
    }
    (lines, None)
}

/// The line of time, and below it the time that has passed and what is going on; all of it in one line
/// where the screen is low.
fn time(page: &Page, room: &Room) -> Option<Node> {
    let (passed, rest) = match page.part("state") {
        Some(Body::Story { title, text, .. }) => (label(title), note(text)),
        _ => return None,
    };
    let Some(Body::Options(all)) = page.part("time") else {
        return Some(row(vec![passed, rest]).gap(14.0).align(Align::Center, Align::Center));
    };
    let e = all.first()?;
    if let Value::Head = e.value {
        return Some(line(e).wide());
    }
    let mut control = wusel_ui::skin::control(&e.value).id(e.id).wide();
    if let Some((_, marks)) = page.marks.iter().find(|(id, _)| *id == e.id) {
        control.marks = marks.clone();
    }
    if room.h < 700.0 || room.touch {
        // (for the moment that it is there, it takes the place of what goes on)
        let rest = if tells_beside(page, room) { news(page).unwrap_or(rest) } else { rest };
        return Some(holds(row(vec![passed, control, rest]).gap(14.0).align(Align::Center, Align::Start), e));
    }
    let news = if tells_beside(page, room) { news(page) } else { None };
    let middle = news.map_or(vec![space().wide()], |n| vec![space().wide(), n, space().wide()]);
    let state = row([vec![passed], middle, vec![rest]].concat()).gap(14.0).align(Align::Center, Align::Start);
    Some(column(vec![holds(control, e), state]).gap(0.0).wide())
}

/// What others have just done.
fn news(page: &Page) -> Option<Node> {
    if let Some(Body::Story { text, .. }) = page.part("news") { Some(note(text).own(Align::Center)) } else { None }
}

/// That stands beside the time and not below it: the screen is low, and the time has a line for it.
fn tells_beside(page: &Page, room: &Room) -> bool {
    let slider = matches!(page.part("time"), Some(Body::Options(o)) if o.first().is_some_and(|e| !matches!(e.value, Value::Head)));
    // (a list makes the bar narrow, and so does a small window)
    let wide = (room.w >= 1150.0 || room.h < 700.0) && page.part("seats").is_none();
    slider && wide && page.part("state").is_some() && is_small(room) && !room.touch
}

/// Below what stands at the upper edge already.
fn lowered(page: &Page, n: Node) -> Node {
    let above = items(page, "above").first().and_then(|i| i.place).map_or(0.0, |p| p.1);
    if above <= 0.0 {
        return n.anchor(0.5, 0.0);
    }
    let free = space().width(Len::Units(1.0)).height(Len::Units(above));
    column(vec![free, n]).gap(0.0).align(Align::Center, Align::Start).anchor(0.5, 0.0)
}

/// Who plays what from here on. A press on a line takes that settlement.
fn resume(p: &People, page: &Page, room: &Room, high: f32) -> Node {
    let choices: &[Entry] = if let Some(Body::Options(o)) = page.part("choices") { o } else { &[] };
    let one = |r: &Person| {
        let cells = r.cells.iter().zip(&p.columns).map(|(c, column)| {
            let choice = if let Cell::Press { id, .. } = c { choices.iter().find(|e| e.id == *id) } else { None };
            let mut n = choice.map_or_else(|| wusel_ui::skin::cell(c, 1, None), wusel_ui::skin::control_of);
            if let Kind::Text(t) = &mut n.kind {
                t.align = column.align;
            }
            n
        });
        press(r.id, row(cells.collect())).plate(Plate::Row).chosen(r.seat.is_some()).pad(0.0, -4.0)
    };
    let rows: Vec<Node> = p.rows.iter().map(one).collect();
    let mut kids = vec![label(&page.title).role(Role::Head), note(&page.note).lines(2)];
    let wide = (room.w - 40.0).min(1180.0);
    let mut columns = p.columns.clone();
    if wide < 1000.0 {
        columns.iter_mut().filter(|c| matches!(c.w, Len::Units(_))).for_each(|c| c.w = Len::Units(c.least));
    }
    // (the rows move where there is no room for all, what is above and below them stays)
    kids.push(table(p.id, columns, rows).height(Len::Fit).most(0.0, high));
    if let Some(Body::Story { text, .. }) = page.part("news") {
        kids.push(note(text).own(Align::Center));
    }
    let (w, h) = (button_side(room).0.max(200.0), button_side(room).1.max(58.0));
    let mut foot: Vec<Node> = Vec::new();
    for i in items(page, "foot") {
        if !foot.is_empty() {
            foot.push(space().wide());
        }
        foot.push(Node { off: i.locked, ..button(i.id, &i.name) }.least(w, h).help(&i.help));
    }
    kids.push(row(foot).align(Align::Center, Align::Start).wide());
    column(kids).gap(10.0).plate(Plate::Sheet).width(Len::Units(wide)).most(wide, high).anchor(0.5, 0.45)
}

pub(crate) fn bar(page: &Page, room: &Room, theme: &Theme, high: f32) -> Option<Node> {
    if let Some(Body::People(p)) = page.part("resume") {
        return Some(resume(p, page, room, high));
    }
    if let Some(Body::Items(l)) = page.part("fold") {
        let all = l.items.iter().map(|i| {
            let mut kids: Vec<Node> = i.sign.map(|s| sign(s, 26.0)).into_iter().collect();
            kids.push(label(&i.name));
            press(i.id, row(kids).gap(8.0).align(Align::Center, Align::Center)).plate(Plate::Tab).help(&i.help)
        });
        return Some(lowered(page, Node { id: l.id, ..row(all.collect()) }.plate(bar_plate(theme))));
    }
    let far = room.w - 40.0;
    let usual: f32 = match page.part("seats") {
        // (buttons for fingers are large: rather a wide bar than a high one)
        _ if room.finger > 90.0 => far,
        Some(_) => 860.0,
        None => 1240.0,
    };
    // (one line of buttons is worth a wider bar)
    let line = ["play", "pace", "more"].map(|s| width(items(page, s), room)).iter().sum::<f32>() + 2.0 * APART + 40.0;
    let most = if line <= far { usual.max(line) } else if is_small(room) { far } else { usual }.min(far);
    let mut kids = Vec::new();
    let list = match page.part("seats") {
        Some(Body::Items(l)) => Some((l.id, l.items.iter().enumerate().map(|(n, i)| named(i, l.chosen == Some(n))).collect())),
        Some(Body::People(p)) => Some((p.id, p.rows.iter().map(settlement).collect())),
        _ => None,
    };
    let (lines, beside) = buttons(page, room, most - 40.0);
    let few = lines.is_empty();
    // (while people choose who plays what, what they are done with stands below the list; all else is at the
    // same place in every match)
    let chooses = matches!(page.part("seats"), Some(Body::People(_)));
    let (above, below) = if chooses { (Vec::new(), lines) } else { (lines, Vec::new()) };
    kids.extend(above);
    kids.extend(match (time(page, room), beside) {
        (Some(time), Some(beside)) => Some(row(vec![column(vec![time]).wide(), beside]).gap(APART).align(Align::Center, Align::Start)),
        (time, beside) => time.or(beside),
    });
    if let Some((id, all)) = list {
        kids.push(label(&page.title).own(Align::Center));
        let all = Node { id, ..column(all) }.gap(4.0);
        // (the list moves, what is above and below it stays)
        kids.push(scroll(page.id.at(3), all).height(Len::Fit));
    }
    kids.extend(below);
    if !tells_beside(page, room) {
        kids.extend(news(page));
    }
    if kids.is_empty() {
        return None;
    }
    let least = if few { 0.0 } else { most.min(640.0) };
    let bar = column(kids).gap(if room.h < 700.0 { 0.0 } else { 4.0 }).align(Align::Stretch, Align::Start).plate(under_lines(theme)).least(least, 0.0).most(most, high);
    let Some(Body::Items(l)) = page.part("menu") else { return Some(lowered(page, bar)) };
    let all = l.items.iter().enumerate().map(|(n, i)| named(i, l.chosen == Some(n))).collect();
    let menu = Node { id: l.id, ..column(all) }.gap(4.0).plate(under_lines(theme)).least(420.0, 0.0).most(most, 0.0).own(Align::End);
    Some(lowered(page, column(vec![bar, menu]).gap(4.0)))
}
