// SPDX-License-Identifier: GPL-3.0-or-later

//! Between the overview and the second view: a box with all soldiers and the ten control groups, one
//! below the other (option `soldiers_box`). It, the second view and the modern overview have a
//! line with their name and a gem at its right end, which leaves nothing but that line. With little room only one of the two
//! is open. (With fewer pages in the panel `below.rs` has boxes of its own.)

use super::below::Part;
use super::edges::WIDTH;
use super::glance::is_soldier;
use super::guise::SWORDSMAN;
use super::plate::Look;
use super::sidebars::{Band, Member};
use super::{Extra, Local, Ui, tables};
use crate::mil_view::sel_kind;
use std::time::{Duration, Instant};
use wusel_formats::guidat::{Container, Control};
use wusel_game::entity::{Id, Kind};
use wusel_game::game::Game;

/// In place of a group's number: everybody.
pub const ALL: u8 = u8::MAX;
/// The line with the name in a box of the second view.
pub(super) const HEAD: i32 = 18;
/// A box of which only that line is left.
pub(super) const STRIP: i32 = 34;
/// The second view with that line, as high as in the original and at least.
const VIEW: i32 = 256 + HEAD;
const VIEW_LEAST: i32 = 140 + HEAD;
/// The frame and the line with the name of the box with the soldiers, and a row of it: usually, with all
/// ten groups, and at least.
const CHROME: i32 = 38;
const ROW: i32 = 27;
const ROW_ALL: i32 = 18;
const ROW_LEAST: i32 = 14;
/// Everybody, and ten groups.
const ROWS: i32 = 11;
/// The switch at the lower end of the panel, between the original's interface and the modern one.
const SWITCH: i32 = 26;
/// Values of the options `soldiers_box` and `second_view`.
const OPEN: i32 = 1;
const FOLDED: i32 = 2;

/// One of the boxes that can be folded.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Which {
    Overview,
    Army,
    View,
}

/// Where one of them is, and whether more than its name is there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Place {
    y: i32,
    high: i32,
    open: bool,
}

/// How high both are in so much room, `None`: not wanted, or no room. `true`: the player wants it open.
/// `groups`: so many have somebody in them.
fn shares(room: i32, army: Option<bool>, view: Option<bool>, groups: i32) -> [Option<(i32, bool)>; 2] {
    let strip = |wanted: Option<bool>| if wanted.is_some() { STRIP } else { 0 };
    // (the view is only there where it can be opened)
    let view = view.filter(|_| room >= VIEW_LEAST);
    if army == Some(true) {
        if view == Some(true) && both_fit(room) {
            let army = CHROME + ROW * ROWS;
            return [Some((army, true)), Some(((room - army).min(VIEW), true))];
        }
        if view != Some(true) {
            let left = room - strip(view) - CHROME;
            let row = if left / ROWS >= ROW_ALL { (left / ROWS).min(ROW) * ROWS } else { (left / (1 + groups)).min(ROW) * (1 + groups) };
            if row >= ROW_LEAST * (1 + groups) {
                return [Some((CHROME + row, true)), view.map(|_| (STRIP, false))];
            }
        }
    }
    let army = army.filter(|_| room >= STRIP + if view.is_some() { VIEW_LEAST } else { 0 });
    let left = room - strip(army);
    [army.map(|_| (STRIP, false)), view.map(|open| if open { (left.min(VIEW), true) } else { (STRIP, false) })]
}

/// Both can be open at once.
fn both_fit(room: i32) -> bool {
    room >= CHROME + ROW * ROWS + VIEW_LEAST
}

/// A line of the box: everybody ([`ALL`]) or a group, and what is in it, the most frequent first.
#[derive(Clone, Debug)]
struct Row {
    n: u8,
    band: Option<Band>,
    members: Vec<(Member, usize)>,
}

/// What is kept of the box between two frames.
#[derive(Default)]
pub(super) struct Army {
    rows: Vec<Row>,
    /// When and for whom they were counted.
    counted: Option<(Instant, u8)>,
    army: Option<Place>,
    view: Option<Place>,
    /// The room there is for both.
    room: i32,
}

impl Army {
    /// Where the last of the two ends.
    pub fn end(&self) -> i32 {
        [self.army, self.view].into_iter().flatten().map(|p| p.y + p.high).max().unwrap_or(0)
    }
}

/// What the player wants of the box with the soldiers.
fn wanted() -> Option<bool> {
    match crate::options::value("soldiers_box") {
        OPEN => Some(true),
        FOLDED => Some(false),
        _ => None,
    }
}

/// The page of the second view with a line for its name above its buttons, so high.
fn with_head(own: &Container, y: i32, high: i32) -> Container {
    let lower = |k: &Control| Control { y: k.y + HEAD as u16, ..k.clone() };
    Container { y: y as u16, height: high as u16, controls: own.controls.iter().map(lower).collect(), ..own.clone() }
}

impl Ui {
    /// The second view has a line with its name, and can be folded.
    pub(super) fn view_has_head(&self) -> bool {
        !self.has_boxes() && !self.script.tutorial_game && crate::options::on("view_farther")
    }

    /// Only the line with its name is left of the second view.
    pub(super) fn view_is_folded(&self) -> bool {
        self.view_has_head() && self.army.view.is_none_or(|p| !p.open)
    }

    /// The boxes below the panel are the modern ones: that is what the switch at its lower end says.
    fn is_modern_below(&self) -> bool {
        crate::options::value("overview") != 0 || wanted().is_some()
    }

    /// Down to here there is room for the boxes: the switch is below them. (In the original's interface
    /// it is there if that leaves it a place.)
    pub(super) fn boxes_end(&self) -> i32 {
        let screen = self.screen.1.min(u16::MAX.into()) as i32;
        if self.has_switch() && self.is_modern_below() { screen - SWITCH } else { screen }
    }

    fn has_switch(&self) -> bool {
        !cfg!(test) && !self.has_boxes() && !self.script.tutorial_game && crate::options::may_open_settings()
    }

    /// The switch, on the stone below the last box.
    pub(super) fn show_switch(&mut self) {
        let pages = self.open.iter().filter_map(|d| self.page(d.container)).filter(|c| matches!(c.slot, 0 | 2 | 4 | 5 | 6));
        let end = pages.map(|c| i32::from(c.y) + i32::from(c.height)).max().unwrap_or(0).max(self.army.end());
        let top = self.screen.1 as i32 - SWITCH;
        if !self.has_switch() || end > top {
            return;
        }
        let line = Extra::local([12.0, top as f32 + 3.0, 180.0, 20.0], tr!("ui-modern-switch"), Local::ModernBelow);
        self.extras.push(Extra { look: Look::Switch, font: 7, on: self.is_modern_below(), tip: Some(tr!("ui-modern-switch")), about: Some(tr!("ui-modern-switch-about")), ..line });
    }

    /// The other interface: all of it at once. The time of the match is there in both.
    pub(super) fn turn_modern_below(&mut self) {
        let to = i32::from(!self.is_modern_below());
        crate::options::choose([("overview", to), ("soldiers_box", to), ("view_farther", to), ("second_view", 0), ("to_the_edges", 1)]);
        if crate::options::value("clock") == 0 {
            crate::options::choose([("clock", 1)]);
        }
        // (its first step is that of the interface it belongs to)
        self.window.begun = false;
        self.window.zoom = 1.0;
    }

    /// Once per frame, below what the overview takes: where the two boxes are.
    pub(super) fn arrange_army(&mut self, top: i32) {
        (self.army.army, self.army.view) = (None, None);
        let head = self.view_has_head();
        let army = wanted().filter(|_| !self.has_boxes() && !self.script.tutorial_game);
        if !head && army.is_none() {
            return;
        }
        let screen = self.boxes_end();
        let view = (self.wants(Part::View) && !self.glance.takes_window()).then(|| crate::options::value("second_view") != FOLDED);
        // (without that line it is the original's box, which nobody folds)
        let view = if head { view } else { view.map(|_| true) };
        self.army.room = screen - top;
        let groups = self.army.rows.iter().filter(|r| r.n != ALL && r.band.is_some()).count() as i32;
        let [a, v] = shares(screen - top, army, view, groups);
        let mut y = top;
        let mut place = |share: Option<(i32, bool)>| {
            let (high, open) = share?;
            y += high;
            Some(Place { y: y - high, high, open })
        };
        (self.army.army, self.army.view) = (place(a), place(v));
        if let (Some(p), Some(own)) = (self.army.view.filter(|p| p.open), self.container(tables::WINDOW)) {
            let page = if head { with_head(own, p.y, p.high) } else { Container { y: p.y as u16, height: p.high.min(own.height.into()) as u16, ..own.clone() } };
            self.lay_as_it_is(tables::WINDOW, page);
        }
    }

    /// The living soldiers of the player that can be given orders, those in towers left out.
    pub(crate) fn army_of(g: &Game, player: u8) -> Vec<Id> {
        let soldier = |e: &&wusel_game::entity::Entity| e.alive && e.owner == player && matches!(&e.kind, Kind::Settler(s) if is_soldier(s.stype));
        g.entities.of(player).filter(soldier).map(|e| e.id).filter(|&id| sel_kind(g, player, id).is_some()).collect()
    }

    /// Four times a second: who is there.
    pub(super) fn count_army(&mut self, g: &Game, player: u8) {
        const AGAIN: Duration = Duration::from_millis(250);
        if wanted().is_none() || self.army.counted.is_some_and(|(at, of)| of == player && at.elapsed() < AGAIN) {
            return;
        }
        self.army.counted = Some((Instant::now(), player));
        let groups = g.mil.players.get(usize::from(player).saturating_sub(1)).map_or(&[][..], |m| &m.groups);
        let row = |n: u8| {
            let ids = if n == ALL { Self::army_of(g, player) } else { groups.get(usize::from(n)).cloned().unwrap_or_default() };
            let (band, members) = self.band(g, n, &ids);
            Row { n, band, members }
        };
        self.army.rows = [ALL].into_iter().chain(1..=9).chain([0]).map(row).collect();
    }

    /// Once per frame, when it is known where they are: what is in the boxes.
    pub(super) fn show_army(&mut self) {
        if let Some(p) = self.army.army {
            self.box_with_name(p, tr!("ui-army-title"), Which::Army);
            if p.open {
                self.show_rows(p);
            }
        }
        if let Some(p) = self.army.view.filter(|_| self.view_has_head()) {
            self.box_with_name(p, tr!("ui-view-title"), Which::View);
        }
    }

    /// The line with the name of the modern overview, whose box is there already.
    pub(super) fn name_overview(&mut self, y: i32, high: i32) {
        self.box_with_name(Place { y, high, open: high > STRIP }, tr!("ui-overview-title"), Which::Overview);
    }

    /// The frame of a box (the overview and the second view have their own), its name, and the gem that
    /// opens or folds it.
    fn box_with_name(&mut self, p: Place, name: String, which: Which) {
        let y = p.y as f32;
        if which == Which::Army || which == Which::View && !p.open {
            self.extras.push(Extra { look: Look::Box, ..Extra::label([0.0, y, WIDTH, p.high as f32], "") });
        }
        self.extras.push(Extra { font: crate::text::TITLE, ..Extra::label([15.0, y + 8.0, 120.0, 18.0], name) });
        if !(cfg!(test) || crate::options::may_open_settings()) {
            return;
        }
        let tip = if p.open { tr!("ui-box-fold") } else { tr!("ui-box-open") };
        // (a finger may take more of the line)
        let rect = if self.touch { [158.0, y + 1.0, 40.0, 33.0] } else { [167.0, y + 7.0, 22.0, 20.0] };
        self.extras.push(Extra { look: Look::Gem { up: p.open }, tip: Some(tip), ..Extra::local(rect, "", Local::Unfold(which)) });
    }

    fn show_rows(&mut self, p: Place) {
        let inner = p.high - CHROME;
        // (the empty ones only where all have room)
        let all = inner / ROWS >= ROW_ALL && inner % ROWS == 0;
        let rows: Vec<Row> = self.army.rows.iter().filter(|r| all || r.n == ALL || r.band.is_some()).cloned().collect();
        let high = (inner / rows.len().max(1) as i32).min(ROW) as f32;
        for (i, row) in rows.into_iter().enumerate() {
            let y = (p.y + 27) as f32 + high * i as f32;
            let everybody = row.n == ALL;
            let count = row.band.map_or(0, |b| b.count);
            let (tip, about) = match row.band {
                _ if everybody => (tr!("ui-army-all", count = count), tr!("ui-army-all-about")),
                Some(b) => (tr!("counters-group", number = b.n, count = b.count, percent = b.percent), tr!("ui-group-about")),
                None => (tr!("ui-group-make", number = row.n), tr!("ui-group-about")),
            };
            // (what is seen of it has no hint: this one has, and takes the click)
            let line = Extra::local([14.0, y, 178.0, high], "", Local::Squad(row.n));
            self.extras.push(Extra { clear: true, tip: Some(tip), about: Some(about), members: row.members, ..line });
            let words = |x: f32, w: f32, text: String, font: u8| Extra { font, ..Extra::label([x, y + (high - 14.0) / 2.0, w, 14.0], text) };
            if !everybody {
                self.extras.push(words(13.0, 16.0, row.n.to_string(), if row.band.is_some() { 12 } else { crate::text::LESS_NOTHING }));
            }
            let Some(b) = row.band else {
                self.extras.push(words(56.0, 100.0, "–".into(), crate::text::LESS_NOTHING));
                continue;
            };
            let who = if everybody { None } else { b.who };
            self.extras.push(Extra { look: Look::Sunken(who), ..Extra::label([31.0, y + 1.0, 26.0, high - 2.0], "") });
            self.extras.push(words(56.0, 48.0, short(b.count), crate::text::COUNT));
            self.extras.push(Extra { bar: Some(b.percent.min(100) as i32), ..Extra::label([106.0, y + ((high - 7.0) / 2.0).round(), 80.0, 7.0], "") });
        }
    }

    /// The arrow of a box: it is opened or folded, and the other one makes room for it where both have none.
    pub(super) fn unfold(&mut self, which: Which) {
        let is_open = |p: Option<Place>| p.is_some_and(|p| p.open);
        let (army, view) = (is_open(self.army.army), is_open(self.army.view));
        let crowded = !both_fit(self.army.room);
        match which {
            Which::Overview => self.unfold_overview(),
            Which::Army if army => crate::options::choose([("soldiers_box", FOLDED)]),
            Which::Army if view && crowded => crate::options::choose([("soldiers_box", OPEN), ("second_view", FOLDED)]),
            Which::Army => crate::options::choose([("soldiers_box", OPEN)]),
            Which::View if view => crate::options::choose([("second_view", FOLDED)]),
            Which::View if army && crowded => crate::options::choose([("second_view", 0), ("soldiers_box", FOLDED)]),
            Which::View => crate::options::choose([("second_view", 0)]),
        }
    }

    /// The figure before a number: who most of them are, or the group of three that stands for all.
    pub(super) fn sunken(&self, who: Option<Member>) -> (Member, usize) {
        who.map_or((Member::Settler(SWORDSMAN), 3), |who| (who, 1))
    }
}

/// A number that has little room.
fn short(n: usize) -> String {
    super::overview::short(n as i64, wusel_menu::words::has_comma(crate::home::gather::language()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Below the overviews of today and the third step, on the usual screens.
    #[test]
    fn rooms_for_both() {
        let (yes, no) = (Some(true), Some(false));
        // 1440 pixels: everything is open, and as high as it can be with the overview folded
        assert_eq!(shares(592, yes, yes, 0), [Some((335, true)), Some((257, true))]);
        assert_eq!(shares(806, yes, yes, 0), [Some((335, true)), Some((VIEW, true))]);
        // 1080: the second view stays, and only the name of the soldiers is there …
        assert_eq!(shares(232, yes, yes, 2), [Some((STRIP, false)), Some((198, true))]);
        // … until one of them is folded: all that have somebody in them have room, also all ten
        assert_eq!(shares(232, yes, no, 6), [Some((CHROME + 7 * 22, true)), Some((STRIP, false))]);
        assert_eq!(shares(232, yes, no, 10), [Some((CHROME + 11 * 14, true)), Some((STRIP, false))]);
        assert_eq!(shares(232, no, no, 3), [Some((STRIP, false)), Some((STRIP, false))]);
        assert_eq!(shares(232, no, yes, 3), [Some((STRIP, false)), Some((198, true))]);
        assert_eq!(shares(232, None, yes, 3), [None, Some((232, true))]);
        // 1024: the second view alone, and both with the original's overview
        assert_eq!(shares(176, yes, yes, 0), [None, Some((176, true))]);
        assert_eq!(shares(256, yes, yes, 0), [Some((STRIP, false)), Some((222, true))]);
        // no room for the second view at all
        assert_eq!(shares(70, yes, yes, 1), [Some((CHROME + 32, true)), None]);
        assert_eq!(shares(70, yes, yes, 2), [Some((STRIP, false)), None]);
        assert_eq!(shares(20, yes, yes, 0), [None, None]);
    }

    /// Never more than there is, never less than can be read, and whatever is wanted open is so if the
    /// other one is folded.
    #[test]
    fn nothing_leaves_the_window() {
        let wants = [None, Some(false), Some(true)];
        for room in 0..1300 {
            for (army, view, groups) in wants.iter().flat_map(|a| wants.iter().flat_map(move |v| (0..=10).map(move |n| (*a, *v, n)))) {
                let all = shares(room, army, view, groups);
                let about = format!("{room}, {army:?}, {view:?}, {groups} groups: {all:?}");
                assert!(all.iter().flatten().map(|s| s.0).sum::<i32>() <= room.max(0), "{about}");
                assert!(all.iter().flatten().all(|s| if s.1 { s.0 > STRIP } else { s.0 == STRIP }), "{about}");
                if let Some((high, true)) = all[0] {
                    assert!((high - CHROME) / (1 + groups) >= ROW_LEAST, "{about}");
                }
                if let Some((high, true)) = all[1] {
                    assert!((VIEW_LEAST..=VIEW).contains(&high), "{about}");
                }
                assert!(room < 480 - 248 || army != Some(true) || view == Some(true) || all[0].is_some_and(|a| a.1), "{about}");
            }
        }
    }
}
