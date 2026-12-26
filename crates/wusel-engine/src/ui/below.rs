// SPDX-License-Identifier: GPL-3.0-or-later

//! What stands below the side panel with fewer pages (option `modern_panel`): three groups that look
//! like the original's fields above them and have no buttons of their own. The pencil in the first
//! line of the first one is for all three: while it is pressed only their names are there, a click on
//! a name takes a group away (it is struck through) or brings it back, and pulling it puts it at
//! another place. Where the pencil has no ground to stand on, the page of the interface has it.
//! Without that option two other ones say what is there (`stock_view`, `second_view`), and with it
//! they do so until somebody has changed something here.

use super::edges::WIDTH;
use super::plate::{Look, SMALLEST};
use super::signs::Sign;
use super::{Extra, Local, Ui, tables};
use crate::glance;
use wusel_formats::guidat::{Container, Control};

/// A box below the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// Goods and people of one's choice (`glance.rs`).
    Numbers,
    Groups,
    /// The original's overview.
    Overview,
    /// The original's second view of the map.
    View,
}

/// All of them, with their names in the settings: never change these.
const PARTS: [(Part, &str); 4] = [(Part::Numbers, "numbers"), (Part::Groups, "groups"), (Part::Overview, "overview"), (Part::View, "view")];

const CORNER: &str = "corner";

impl Part {
    /// The box is one of the game's own.
    fn container(self) -> Option<usize> {
        match self {
            Part::Overview => Some(tables::OVERVIEW),
            Part::View => Some(tables::WINDOW),
            _ => None,
        }
    }

    fn name(self) -> String {
        match self {
            Part::Numbers | Part::Overview => tr!("ui-below-stocks"),
            Part::Groups => tr!("ui-below-groups"),
            Part::View => tr!("ui-below-view"),
        }
    }

    /// What it is, for the pointer.
    fn about(self) -> String {
        match self {
            Part::Numbers => tr!("ui-below-numbers-tip"),
            Part::Overview => tr!("ui-below-overview-tip"),
            Part::Groups => tr!("ui-below-groups-tip"),
            Part::View => tr!("opt-second-view-desc"),
        }
    }

    /// One's own numbers and the overview are the same group.
    fn is_stocks(self) -> bool {
        matches!(self, Part::Numbers | Part::Overview)
    }
}

/// One of the three groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Line {
    pub part: Part,
    pub on: bool,
}

/// The name of a group is a button without a frame: so high.
const NAME: i32 = 26;
/// The same with the names one below the other.
const ROW: i32 = 22;
/// What the frame of a box takes above and below, and at the left.
const FRAME: i32 = 10;
/// The box with the names: with less room below the panel there is nothing to change.
const NAMES: i32 = NAME + 2 * FRAME;
/// The least the second view has.
const VIEW_LEAST: i32 = 174;
/// The pencil: where it begins, how wide it and how high the place for a finger is.
const PENCIL: [f32; 3] = [176.0, 21.0, 30.0];
/// So much narrower are the numbers and the squads it stands beside.
pub(super) const FOR_PENCIL: i32 = 20;

/// These two options (`stock_view` and `second_view`) want this below the panel, where it looks as in
/// the original.
fn asked(part: Part, [stocks, view]: [i32; 2]) -> bool {
    match part {
        Part::Numbers | Part::Groups => stocks == glance::NUMBERS,
        Part::Overview => matches!(stocks, glance::PANEL | glance::BOTH),
        Part::View => stocks != glance::NUMBERS && view == 0,
    }
}

/// The three groups as those options have them.
fn lines_of([stocks, view]: [i32; 2]) -> Vec<Line> {
    let own = asked(Part::Numbers, [stocks, view]);
    let first = if own { Part::Numbers } else { Part::Overview };
    vec![
        Line { part: first, on: asked(first, [stocks, view]) },
        Line { part: Part::View, on: view == 0 },
        Line { part: Part::Groups, on: true },
    ]
}

fn options() -> [i32; 2] {
    ["stock_view", "second_view"].map(crate::options::value)
}

/// What the option `stock_view` has to say for these boxes, and for the bar at the top right.
fn stocks_of(bar: bool, lines: &[Line]) -> i32 {
    let is = |part| lines.iter().any(|l| l.part == part && l.on);
    match (bar, is(Part::Overview)) {
        (true, true) => glance::BOTH,
        (true, false) => glance::CORNER,
        (false, _) if is(Part::Numbers) => glance::NUMBERS,
        (false, true) => glance::PANEL,
        (false, false) => glance::NOTHING,
    }
}

/// The groups when that option has been changed: the others stay.
fn with_stocks(mut lines: Vec<Line>, stocks: i32) -> Vec<Line> {
    for l in lines.iter_mut().filter(|l| l.part.is_stocks()) {
        l.on = matches!(stocks, glance::PANEL | glance::BOTH | glance::NUMBERS);
        // (which of the two it was is kept while it is away)
        if l.on {
            l.part = if stocks == glance::NUMBERS { Part::Numbers } else { Part::Overview };
        }
    }
    lines
}

/// Those two options want this box below the panel.
pub(super) fn is_asked(part: Part) -> bool {
    asked(part, options())
}

/// For the settings: what the options were, and then every group, `-` before those that are not there.
/// `corner`: the second view is over the land.
fn written([stocks, view]: [i32; 2], lines: &[Line], corner: bool) -> String {
    let name = |part| PARTS.iter().find(|p| p.0 == part).map_or("", |p| p.1);
    let mut out = format!("{stocks}{view}");
    for l in lines {
        out += &format!(",{}{}", if l.on { "" } else { "-" }, name(l.part));
    }
    if corner {
        out += &format!(",{CORNER}");
    }
    out
}

#[cfg(not(test))]
fn kept() -> String {
    crate::settings::get().panel_below
}

#[cfg(not(test))]
fn keep(all: String) {
    crate::settings::update(|s| s.panel_below = all);
}

#[cfg(test)]
thread_local! {
    /// (each test has settings of its own)
    pub(super) static KEPT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

#[cfg(test)]
fn kept() -> String {
    KEPT.with_borrow(String::clone)
}

#[cfg(test)]
fn keep(all: String) {
    KEPT.set(all);
}

/// What was written, if the options are still the same: whoever changes them wants what they say.
fn read(kept: &str, now: [i32; 2]) -> Option<(Vec<Line>, bool)> {
    let mut words = kept.split(',');
    if words.next()? != format!("{}{}", now[0], now[1]) {
        return None;
    }
    let mut all: Vec<Line> = Vec::new();
    let mut corner = false;
    for word in words {
        corner |= word == CORNER;
        let name = word.trim_start_matches('-');
        let Some(&(part, _)) = PARTS.iter().find(|p| p.1 == name) else { continue };
        if all.iter().all(|l| l.part != part && !(l.part.is_stocks() && part.is_stocks())) {
            all.push(Line { part, on: name == word });
        }
    }
    // (one that is missing is there for whoever switches it on)
    for l in lines_of(now) {
        if all.iter().all(|k| k.part != l.part && !(k.part.is_stocks() && l.part.is_stocks())) {
            all.push(Line { on: false, ..l });
        }
    }
    Some((all, corner))
}

/// Where a group is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Placed {
    pub part: Part,
    pub y: i32,
    pub high: i32,
}

/// A group that wants to be there: how high it is with much room, and how high with little.
#[derive(Clone, Copy, Debug)]
struct Wish {
    part: Part,
    all: i32,
    least: i32,
    /// Anything between the two is good, too.
    any: bool,
}

/// From this height on, one below the other, in the order of the player. Those without room are left
/// out. What is left then is for the first ones, and the rest of it for the second view.
fn stack(top: i32, room: i32, wishes: &[Wish]) -> Vec<Placed> {
    let mut left = room;
    let mut there = Vec::new();
    for w in wishes {
        if w.least <= left {
            left -= w.least;
            there.push((*w, w.least));
        }
    }
    for view in [false, true] {
        for (w, high) in there.iter_mut().filter(|t| (t.0.part == Part::View) == view) {
            let more = w.all - w.least;
            let more = if more <= left { more } else if w.any { left } else { 0 };
            *high += more;
            left -= more;
        }
    }
    let mut y = top;
    let place = |(w, high): (Wish, i32)| {
        y += high;
        Placed { part: w.part, y: y - high, high }
    };
    there.into_iter().map(place).collect()
}

/// A name is held: whose, since where, and whether it was pulled.
#[derive(Clone, Copy)]
struct Pull {
    part: Part,
    from: (f32, f32),
    pulled: bool,
}

/// Where what changes the groups is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Way {
    /// There is nothing to change: the window ends too soon.
    #[default]
    Nowhere,
    /// The pencil.
    Pencil,
    /// The page of the interface has it.
    Page,
}

/// What is kept of all that between two frames.
#[derive(Default)]
pub(super) struct Below {
    lines: Vec<Line>,
    /// Those that have room.
    pub placed: Vec<Placed>,
    /// Where the last of them ends.
    pub end: i32,
    /// Only the names are there, to be switched and pulled.
    pub editing: bool,
    pub way: Way,
    /// The group with the pencil.
    pub lead: Option<Part>,
    /// Where the names are, and whether one is below the other.
    names: Vec<(Part, [f32; 4])>,
    in_rows: bool,
    pull: Option<Pull>,
    /// The second view is a window over the land (`in_land.rs`): always, or until it is closed; and
    /// where it is now.
    pub corner: bool,
    pub looks: bool,
    pub in_land: Option<[f32; 4]>,
}

/// The names beside each other from here on, each as wide as its words need: how much smaller they
/// are, and where each begins and ends. `None`: they are too long for that.
fn beside(from: f32, room: f32, words: &[f32]) -> Option<Vec<[f32; 2]>> {
    const AROUND: f32 = 10.0;
    let free = room - AROUND * words.len() as f32;
    let all: f32 = words.iter().sum();
    let k = (free / all.max(1.0)).min(1.0);
    if k < SMALLEST {
        return None;
    }
    // (what is left is for all of them)
    let more = AROUND + (free - all * k) / words.len().max(1) as f32;
    let mut at = from;
    let place = |w: &f32| {
        let wide = w * k + more;
        at += wide;
        [at - wide, wide]
    };
    Some(words.iter().map(place).collect())
}

impl Below {
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
}

impl Ui {
    /// The player wants this below the panel, and the second view as it is now.
    pub(super) fn keep_below(&mut self, lines: Vec<Line>) {
        keep(written(options(), &lines, self.modern.below.corner));
        self.modern.below.lines = lines;
    }

    /// The same, and the option for the stocks says it, too: the bar and the boxes agree.
    fn keep_stocks(&mut self, bar: bool, lines: Vec<Line>) {
        let stocks = stocks_of(bar, &lines);
        // (the tests share their options)
        if stocks != glance::view() && crate::options::may_open_settings() && !cfg!(test) {
            crate::options::choose([("stock_view", stocks)]);
        }
        self.keep_below(lines);
    }

    /// The bar at the top right comes or goes. The group in the panel stays, but one's own numbers are
    /// in only one of the two.
    pub(super) fn turn_bar(&mut self) {
        let bar = !glance::bar();
        let mut lines = self.modern.below.lines.clone();
        for l in lines.iter_mut().filter(|l| bar && l.part == Part::Numbers) {
            l.part = Part::Overview;
        }
        self.keep_stocks(bar, lines);
    }

    /// The option for the stocks was changed at the bar or in its list.
    pub(super) fn follow_stocks(&mut self) {
        if self.has_boxes() {
            self.keep_below(with_stocks(self.modern.below.lines.clone(), glance::view()));
        }
        self.tell_room_below();
    }

    /// This group is wanted.
    pub(super) fn wants(&self, part: Part) -> bool {
        if self.has_boxes() {
            self.modern.below.lines.iter().any(|l| l.part == part && l.on)
        } else {
            asked(part, options())
        }
    }

    /// Once per frame, before anything asks for them.
    pub(super) fn settle_below(&mut self) {
        let now = options();
        (self.modern.below.lines, self.modern.below.corner) = match self.has_boxes() {
            true => read(&kept(), now).unwrap_or_else(|| (lines_of(now), false)),
            false => (Vec::new(), false),
        };
        if !self.has_boxes() {
            (self.modern.below.lead, self.modern.below.editing) = (None, false);
        }
        let [numbers, groups] = [Part::Numbers, Part::Groups].map(|p| self.wants(p));
        self.glance.settle(numbers, groups, self.has_boxes());
    }

    /// Where a group has its place now.
    pub(super) fn below_at(&self, part: Part) -> Option<Placed> {
        self.modern.below.placed.iter().find(|p| p.part == part).copied()
    }

    /// How high the groups that are wanted would be; `lead` has the pencil beside it.
    fn wishes(&mut self, lead: Option<Part>, room: i32) -> Vec<Wish> {
        self.modern.below.lead = lead;
        let mut wishes = Vec::new();
        for l in self.modern.below.lines.clone().into_iter().filter(|l| l.on && room >= NAMES) {
            let [all, least] = match l.part.container() {
                Some(c) => {
                    let all = self.container(c).map_or(0, |c| c.height.into());
                    [all, if l.part == Part::View { VIEW_LEAST } else { all }]
                }
                None if l.part == Part::Groups => self.groups_high(),
                None => self.numbers_high(room),
            };
            if all > 0 {
                wishes.push(Wish { part: l.part, all, least, any: !l.part.is_stocks() });
            }
        }
        wishes
    }

    /// Where everything below the panel is, when it is known what is in it.
    pub(super) fn arrange_below(&mut self) {
        let top = self.pages_end();
        let room = self.screen.1 as i32 - top;
        // (the first one that has room has the pencil, and that can make it higher)
        let first = |placed: &[Placed]| placed.first().map(|p| p.part);
        let mut placed = stack(top, room, &self.wishes(None, room));
        let lead = first(&placed);
        placed = stack(top, room, &self.wishes(lead, room));
        let fits = first(&placed) == lead;
        if !fits {
            placed = stack(top, room, &self.wishes(None, room));
        }
        let ground = crate::options::on("to_the_edges");
        self.modern.below.way = match (room >= NAMES, lead) {
            (false, _) => Way::Nowhere,
            (_, Some(_)) if fits => Way::Pencil,
            (_, None) if ground => Way::Pencil,
            _ => Way::Page,
        };
        self.modern.below.editing &= room >= NAMES;
        let mut end = top;
        if self.modern.below.editing {
            end += self.name_groups(top, room, &placed);
            placed.clear();
        } else if self.modern.below.way == Way::Pencil {
            let [x, w, h] = PENCIL;
            let pencil = Extra::local([x, (top + FRAME + 2) as f32, w, h], "", Local::Customise);
            self.extras.push(Extra { look: Look::Sign(Sign::Pencil), tip: Some(tr!("ui-below-edit-tip")), ..pencil });
        }
        self.modern.below.end = placed.last().map_or(end, |p| p.y + p.high);
        self.modern.below.placed = placed;
        for part in [Part::Overview, Part::View] {
            let Some(c) = part.container() else { continue };
            if let (Some(p), Some(own)) = (self.below_at(part), self.container(c)) {
                let lead = self.modern.below.lead == Some(part);
                let controls = own.controls.iter().map(|k| if lead { beside_pencil(part, k) } else { k.clone() }).collect();
                let page = Container { y: p.y as u16, height: p.high as u16, controls, ..own.clone() };
                self.lay_as_it_is(c, page);
            }
        }
        self.arrange_view();
        self.open_below();
    }

    /// The names instead of the groups, from this height on, and how high that is. `there`: those that
    /// have room.
    fn name_groups(&mut self, top: i32, room: i32, there: &[Placed]) -> i32 {
        let lines = self.modern.below.lines.clone();
        let blank = Extra::label([0.0; 4], "");
        let words: Vec<f32> = lines.iter().map(|l| self.text.line_width(&l.part.name(), blank.font)).collect();
        let (left, wide) = (FRAME as f32, PENCIL[0] - FRAME as f32);
        let high_in_rows = ROW * lines.len() as i32 + 2 * FRAME;
        let in_line = beside(left, wide, &words);
        let in_rows = in_line.is_none() && high_in_rows <= room;
        let high = if in_rows { high_in_rows } else { NAMES };
        self.extras.push(Extra { look: Look::Box, ..Extra::label([0.0, top as f32, WIDTH, high as f32], "") });
        let each = wide / lines.len().max(1) as f32;
        let places = in_line.unwrap_or_else(|| (0..lines.len()).map(|i| [left + each * i as f32, each]).collect());
        self.modern.below.names.clear();
        self.modern.below.in_rows = in_rows;
        let held = self.modern.below.pull.filter(|p| p.pulled).map(|p| p.part);
        for (i, (l, [x, w])) in lines.into_iter().zip(places).enumerate() {
            let y = (top + FRAME) as f32;
            let at = if in_rows { [left, y + (ROW * i as i32) as f32, wide, ROW as f32] } else { [x.round(), y, w.floor(), NAME as f32] };
            self.modern.below.names.push((l.part, at));
            let has_room = !l.on || there.iter().any(|p| p.part == l.part) || l.part == Part::Groups && self.glance.has_no_groups();
            let about = if has_room { l.part.about() } else { tr!("ui-below-no-room") };
            let tip = format!("{about} {}", tr!("ui-below-turn"));
            let name = Extra::local(at, l.part.name(), Local::Below(l.part));
            self.extras.push(Extra { look: Look::Name { held: held == Some(l.part) }, center: !in_rows, on: l.on, tip: Some(tip), ..name });
        }
        let [x, w, _] = PENCIL;
        let done = Extra::local([x, (top + FRAME) as f32, w, NAME as f32], "", Local::Customise);
        self.extras.push(Extra { look: Look::Sign(Sign::Done), on: true, tip: Some(tr!("ui-below-done")), ..done });
        high
    }

    /// The names instead of the groups, or the groups again.
    pub(super) fn customise(&mut self) {
        self.modern.below.editing = !self.modern.below.editing;
        self.modern.below.pull = None;
    }

    /// Where the pages of the panel end.
    pub(super) fn pages_end(&self) -> i32 {
        let pages = self.open.iter().filter_map(|d| self.container(d.container)).filter(|c| matches!(c.slot, 0 | 2 | 6));
        pages.map(|c| i32::from(c.y) + i32::from(c.height)).max().unwrap_or(600)
    }

    /// Where the land begins in the lowest rows of the window, so many: beside the panel, and beside
    /// a wide page that reaches down to there.
    pub(super) fn beside_pages(&self, rows: f32) -> f32 {
        let top = self.screen.1 as f32 - rows;
        let pages = self.open.iter().filter_map(|d| self.page(d.container)).filter(|c| matches!(c.slot, 0 | 2 | 6));
        let low = pages.filter(|c| f32::from(c.y) + f32::from(c.height) > top);
        low.map(|c| f32::from(c.x) + f32::from(c.width)).fold(super::edges::WIDTH, f32::max)
    }

    /// Where the panel ends with all that is below it.
    pub(super) fn below_end(&self) -> i32 {
        self.modern.below.end.max(self.pages_end())
    }

    /// The game's own boxes below the panel are open or not.
    pub(super) fn open_below(&mut self) {
        for part in [Part::Overview, Part::View] {
            let Some(c) = part.container() else { continue };
            let Some((slot, bottom)) = self.container(c).map(|k| (k.slot, i64::from(k.y) + i64::from(k.height))) else { continue };
            let there = if self.has_boxes() {
                self.below_at(part).is_some() || part == Part::View && self.view_in_land().is_some()
            } else {
                bottom <= i64::from(self.screen.1) && self.wants(part) && !(part == Part::View && self.glance.takes_window())
            };
            if there && !self.is_open(c) {
                self.open_container(c);
            } else if !there && self.is_open(c) {
                self.close_slot(slot);
            }
        }
    }

    /// A name is taken: let go where it was it switches its group, and pulled it goes elsewhere.
    pub(super) fn hold_name(&mut self, part: Part) {
        self.modern.below.pull = Some(Pull { part, from: self.pointer, pulled: false });
    }

    /// The group is there or not.
    pub(super) fn turn_group(&mut self, part: Part) {
        let mut lines = self.modern.below.lines.clone();
        let Some(l) = lines.iter_mut().find(|l| l.part == part) else { return };
        l.on = !l.on;
        let on = l.on;
        if part.is_stocks() {
            // (numbers of one's own are in the bar or in the panel)
            self.keep_stocks(glance::bar() && !(part == Part::Numbers && on), lines);
            self.tell_room_below();
            return;
        }
        if part == Part::View && on {
            // (there is one)
            (self.modern.below.corner, self.modern.below.looks) = (false, false);
        }
        self.keep_below(lines);
    }

    /// The pointer moves with a name: it comes after all those whose middle it has passed.
    pub(super) fn pull_below(&mut self, (x, y): (f32, f32)) {
        let Some(pull) = &mut self.modern.below.pull else { return };
        pull.pulled |= (x - pull.from.0).abs().max((y - pull.from.1).abs()) > 5.0;
        let part = pull.part;
        if !pull.pulled {
            return;
        }
        let below = &self.modern.below;
        let passed = |r: &[f32; 4]| if below.in_rows { r[1] + r[3] / 2.0 < y } else { r[0] + r[2] / 2.0 < x };
        let to = below.names.iter().filter(|n| n.0 != part && passed(&n.1)).count();
        let mut lines = below.lines.clone();
        let Some(at) = lines.iter().position(|l| l.part == part) else { return };
        if to != at && to < lines.len() {
            let line = lines.remove(at);
            lines.insert(to, line);
            self.keep_below(lines);
        }
    }

    /// It is let go.
    pub(super) fn drop_below(&mut self) {
        if let Some(pull) = self.modern.below.pull.take().filter(|p| !p.pulled) {
            self.turn_group(pull.part);
        }
    }
}

/// The first line of one of the game's own boxes makes room for the pencil at its right end.
fn beside_pencil(part: Part, k: &Control) -> Control {
    // (above the line between the goods and the people)
    const GOODS: u16 = 70;
    let mut k = k.clone();
    match part {
        Part::Overview if k.y < GOODS && k.width < 60 => k.x -= k.x.saturating_sub(14) / 9,
        Part::View if k.id == tables::CROSSHAIR => k.x -= 12,
        _ => {}
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish(part: Part, all: i32, least: i32) -> Wish {
        Wish { part, all, least, any: !part.is_stocks() }
    }

    /// Without a word from the player it is what the options say, and what the player says stays until
    /// one of them changes.
    #[test]
    fn the_players_groups_are_kept() {
        let on = |now| lines_of(now).into_iter().filter(|l| l.on).map(|l| l.part).collect::<Vec<_>>();
        assert_eq!(on([glance::PANEL, 0]), [Part::Overview, Part::View, Part::Groups]);
        assert_eq!(on([glance::PANEL, 1]), [Part::Overview, Part::Groups]);
        assert_eq!(on([glance::CORNER, 0]), [Part::View, Part::Groups]);
        assert_eq!(on([glance::BOTH, 0]), [Part::Overview, Part::View, Part::Groups]);
        assert_eq!(on([glance::NOTHING, 1]), [Part::Groups]);
        assert_eq!(on([glance::NUMBERS, 0]), [Part::Numbers, Part::View, Part::Groups]);
        for stocks in [glance::NOTHING, glance::NUMBERS] {
            let mut mine = lines_of([stocks, 1]);
            mine.swap(0, 2);
            mine[0].on = false;
            for corner in [false, true] {
                let kept = written([stocks, 1], &mine, corner);
                assert_eq!(read(&kept, [stocks, 1]), Some((mine.clone(), corner)));
                assert_eq!(read(&kept, [stocks, 0]), None);
            }
        }
        assert_eq!(read("", [3, 1]), None);
        // (by hand, or from another version)
        let (odd, corner) = read("31,-numbers,what,overview,view", [3, 1]).unwrap();
        assert!(!corner);
        assert_eq!(odd.iter().map(|l| (l.part, l.on)).collect::<Vec<_>>(), [(Part::Numbers, false), (Part::View, true), (Part::Groups, false)]);
    }

    /// The option for the stocks and the group with them say the same.
    #[test]
    fn the_bar_and_the_groups_agree() {
        for stocks in [glance::PANEL, glance::CORNER, glance::BOTH, glance::NOTHING, glance::NUMBERS] {
            let bar = matches!(stocks, glance::CORNER | glance::BOTH);
            assert_eq!(stocks_of(bar, &lines_of([stocks, 0])), stocks);
            for before in 0..=4 {
                let lines = with_stocks(lines_of([before, 0]), stocks);
                assert_eq!(stocks_of(bar, &lines), stocks, "{before}: {lines:?}");
                assert!(lines.len() == 3 && lines[1..].iter().all(|l| l.on), "{before}, {stocks}: {lines:?}");
            }
        }
        // one's own numbers are still there after they were away
        let mut lines = with_stocks(lines_of([glance::NUMBERS, 0]), glance::NOTHING);
        assert!(lines[0] == Line { part: Part::Numbers, on: false });
        lines[0].on = true;
        assert_eq!(stocks_of(false, &lines), glance::NUMBERS);
    }

    /// The names stand beside each other within their room, and too long ones do not.
    #[test]
    fn names_in_one_line() {
        for words in [[30.0, 40.0, 35.0], [55.0, 60.0, 50.0], [20.0, 20.0, 90.0]] {
            let all = beside(10.0, 166.0, &words).unwrap();
            let mut at = 10.0;
            for (&[x, w], word) in all.iter().zip(words) {
                assert!((x - at).abs() < 0.01 && w >= word * SMALLEST + 6.0, "{words:?}: {all:?}");
                at += w;
            }
            assert!((at - 176.0).abs() < 0.01, "{words:?}: {all:?}");
        }
        assert_eq!(beside(10.0, 166.0, &[60.0, 60.0, 60.0]), None);
    }

    /// The second view takes what the squads leave, but never less than it needs.
    #[test]
    fn the_view_takes_the_rest() {
        let all = [wish(Part::Overview, 168, 168), wish(Part::View, 256, 174), wish(Part::Groups, 72, 46)];
        for (room, high) in [(600, vec![168, 256, 72]), (424, vec![168, 184, 72]), (398, vec![168, 174, 56]), (387, vec![168, 174]), (274, vec![168, 72]), (174, vec![168])] {
            assert_eq!(stack(626, room, &all).iter().map(|p| p.high).collect::<Vec<_>>(), high, "{room}");
        }
    }

    /// One below the other within the room, and nothing that is in the way of what comes first.
    #[test]
    fn groups_have_room() {
        let all = [wish(Part::Numbers, 150, 60), wish(Part::Groups, 100, 46), wish(Part::View, 256, 174)];
        for room in 0..900 {
            let placed = stack(600, room, &all);
            let mut y = 600;
            for p in &placed {
                let w = all.iter().find(|w| w.part == p.part).unwrap();
                assert!(p.y == y && (w.least..=w.all).contains(&p.high) && (w.any || [w.least, w.all].contains(&p.high)), "{room}: {placed:?}");
                y += p.high;
            }
            assert!(y <= 600 + room, "{room}: {placed:?}");
            // (whoever has all the room gets everything)
            assert!(room < 506 || placed.iter().map(|p| p.high).sum::<i32>() == 506, "{room}: {placed:?}");
            assert!(room < 280 || placed.len() == 3, "{room}: {placed:?}");
        }
        // the first one comes first, and one without room does not keep the next ones away
        assert_eq!(stack(0, 170, &[all[2], all[0]]).iter().map(|p| p.part).collect::<Vec<_>>(), [Part::Numbers]);
        assert_eq!(stack(0, 200, &[all[2], all[0]]).iter().map(|p| p.part).collect::<Vec<_>>(), [Part::View]);
    }
}
