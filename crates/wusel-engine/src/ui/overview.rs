// SPDX-License-Identifier: GPL-3.0-or-later

//! The overview below the side panel (option `overview`). As in the original it has eleven numbers;
//! the modern one, higher by a third, also says what of the goods, beds, diggers and builders is free
//! or missing, and how many soldiers of each level there are. A
//! small handle on the frame changes between the two. Everything here is only shown.

use super::below::{Part, VIEW_LEAST};
use super::glance::{FOOD, WEAPONS, What, outline};
use super::guise::SWORDSMAN;
use super::panels::Stats;
use super::plate::Look;
use super::sidebars::Member;
use super::{Extra, Local, Ui, tables};
use crate::objects::{Sets, SpriteCache};
use crate::sprite::{Batch, SpriteRef};
use crate::text::{self, Align};
use std::time::{Duration, Instant};
use wusel_formats::guidat::Container;
use wusel_game::game::Game;
use wusel_game::ids::{good, settler};
use wusel_game::military;

type Rect = [f32; 4];
/// A picture's parts, and where they are.
type Parts = Vec<(SpriteRef, [f32; 2])>;

/// How high the modern overview is with the frame around it.
const HIGH: i32 = 230;
/// Where the middle of each column is, from the box's left end on: goods and people, and soldiers.
const COLUMNS: [f32; 5] = [32.0, 68.0, 104.0, 140.0, 175.0];
const SOLDIERS: [f32; 5] = [32.0, 67.0, 103.0, 138.0, 176.0];
/// Strength abroad and at home, and mana: where the small pictures' middles are.
const NARROW: [f32; 3] = [28.0, 88.0, 150.0];
/// The golden lines between the rows, and the one before the sum of the soldiers: controls of the
/// original's page, and where they are here.
const ACROSS: (u16, f32, [f32; 3]) = (640, 16.0, [66.0, 134.0, 158.0]);
const UPRIGHT: (u16, [f32; 2], f32) = (641, [154.0, 166.0], 47.0);
/// The pictures of the goods, of the beds, of a soldier, and of strength and mana there.
const OF_GOODS: [u16; 5] = [618, 619, 621, 620, 629];
const OF_BEDS: u16 = 627;
const OF_SOLDIERS: u16 = 628;
const OF_STRENGTH: [u16; 3] = [634, 635, 636];
const CAPTAIN: u16 = 44;

/// So many minutes ago is what the goods are compared with.
const MINUTES: usize = 5;

/// The goods of the first row: what each picture stands for.
const GOODS: [&[u8]; 5] = [&[good::BOARD], &[good::STONE], &[good::GOLDBAR], WEAPONS, FOOD];

/// The handle on the frame, and how large it is for a finger.
const HANDLE: [f32; 2] = [34.0, 13.0];
const FOR_FINGERS: [f32; 2] = [90.0, 40.0];

/// What the goods are compared with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Since {
    /// Nothing is known of then: the savegame is an old one.
    #[default]
    Unknown,
    /// The match is younger than that.
    Start,
    Minutes,
}

/// All numbers of the modern overview.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Numbers {
    /// How many there are of [`GOODS`], each kind by itself, and how many more than then.
    pub goods: [Vec<(u32, i64)>; 5],
    pub since: Since,
    /// What of each picture's goods is left, or how much is missing (less than nothing).
    pub left: [i64; 5],
    /// Who can learn a trade, and who of them has nothing to do.
    pub settlers: [u32; 2],
    /// Those that stay carriers in any case.
    pub kept: u32,
    pub beds: u32,
    /// Beds for nobody, or how many are missing (less than nothing).
    pub free_beds: i64,
    /// Who will still come out of new houses: already taken off.
    pub to_come: u32,
    /// All, and those without work.
    pub diggers: [u32; 2],
    pub builders: [u32; 2],
    pub priests: u32,
    /// In percent, abroad and at home.
    pub strength: [i32; 2],
    pub mana: u32,
    pub levels: [u32; 3],
    pub captains: u32,
}

impl Numbers {
    /// `then`: the goods of a while ago.
    pub fn of(g: &Game, s: &Stats, player: u8, left: [i64; 5], then: Option<&[u32]>, since: Since) -> Self {
        let pi = usize::from(player).saturating_sub(1);
        let Some(ps) = g.players.get(pi) else { return Self::default() };
        let of = |stype: u16| s.settlers.get(&(player, stype)).copied().unwrap_or(0);
        let now = s.goods.get(pi).map_or(&[][..], |all| all);
        let [spare, free, kept] = s.carriers(ps.min_carriers);
        let mut levels = [0; 3];
        for stype in (29..=43).chain(61..=63) {
            levels[usize::from(military::level(stype).clamp(1, 3)) - 1] += of(stype);
        }
        Self {
            goods: GOODS.map(|kinds| kinds.iter().map(|&kind| change(now, then, kind)).collect()),
            since,
            left,
            settlers: [spare, free],
            kept,
            beds: ps.beds,
            free_beds: free_beds(ps.beds, of(settler::CARRIER), s.to_come),
            to_come: s.to_come,
            diggers: [of(settler::DIGGER), s.waiting[1]],
            builders: [of(settler::BUILDER), s.waiting[2]],
            priests: of(settler::PRIEST),
            strength: [g.offence(player), g.defence(player)].map(|of_256| of_256 * 100 / 256),
            mana: ps.mana,
            levels,
            captains: of(44),
        }
    }

    /// All soldiers: those of every level and the captains, no priests.
    pub fn soldiers(&self) -> u32 {
        self.levels.iter().sum::<u32>() + self.captains
    }

    /// How many there are of a picture of the first row, and how many more than then.
    pub fn stock(&self, place: usize) -> (u32, i64) {
        self.goods[place].iter().fold((0, 0), |(n, more), kind| (n + kind.0, more + kind.1))
    }
}

/// So many of a good, and how many more than then.
fn change(now: &[u32], then: Option<&[u32]>, kind: u8) -> (u32, i64) {
    let of = |all: &[u32]| all.get(usize::from(kind)).copied().unwrap_or(0);
    (of(now), then.map_or(0, |then| i64::from(of(now)) - i64::from(of(then))))
}

/// So many can be pulled down before carriers strike. Who is still to come out of a new house wants
/// one of them, too.
fn free_beds(beds: u32, carriers: u32, to_come: u32) -> i64 {
    i64::from(beds) - i64::from(carriers) - i64::from(to_come)
}

/// The goods of five minutes ago among those of every full minute, the newest first (`None`: there
/// is no such minute; without goods: nobody has written them down). In a younger match those of its
/// beginning.
pub(super) fn then<'a>(minutes: impl Fn(usize) -> Option<&'a [u32]>, young: bool) -> (Option<&'a [u32]>, Since) {
    let known = |ago: usize| minutes(ago).filter(|goods| !goods.is_empty());
    if let Some(goods) = known(MINUTES) {
        return (Some(goods), Since::Minutes);
    }
    match (0..MINUTES).rev().find_map(known).filter(|_| young) {
        Some(goods) => (Some(goods), Since::Start),
        None => (None, Since::Unknown),
    }
}

/// The match has not lasted that long.
pub(super) fn is_young(tick: u32) -> bool {
    tick < (MINUTES as u32 + 1) * super::history::MINUTE
}

/// A number as short as it has to be there: every digit below ten thousand, then 12.4k, 124k and
/// 1.2M. Never more than there is. `comma`: 12,4k.
pub(super) fn short(n: i64, comma: bool) -> String {
    let much = n.unsigned_abs();
    let minus = if n < 0 { "−" } else { "" };
    let (one, sign) = match much {
        0..10_000 => return format!("{minus}{much}"),
        10_000..1_000_000 => (1_000, 'k'),
        _ => (1_000_000, 'M'),
    };
    let (whole, tenth) = (much / one, much % one * 10 / one);
    if whole >= 100 || tenth == 0 {
        return format!("{minus}{whole}{sign}");
    }
    format!("{minus}{whole}{}{tenth}{sign}", if comma { ',' } else { '.' })
}

/// Every digit, in groups of three as this language writes them.
pub(super) fn exact(n: i64, language: &str) -> String {
    let between = match language {
        "de" | "es" => '.',
        "fr" | "ru" | "pl" => '\u{a0}',
        _ => ',',
    };
    let digits = n.unsigned_abs().to_string();
    let mut out = String::from(if n < 0 { "−" } else { "" });
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(between);
        }
        out.push(c);
    }
    out
}

/// What stands somewhere in the box.
#[derive(Clone, Debug, PartialEq)]
enum Piece {
    /// The picture that this control of the original's page has.
    Control(u16),
    /// Somebody of the player's own people.
    Who(u16),
    /// Three of them, one before the other.
    Group,
    Across,
    Upright,
    /// A number in letters of this kind; `true`: it begins at the left.
    Number(String, u8, bool),
}

/// What the modern overview shows between two frames.
#[derive(Default)]
pub(super) struct Overview {
    /// The numbers, and where the box is. `None`: it is the original's.
    shown: Option<(Numbers, [f32; 2])>,
    /// What was left of the goods when that was counted last, and for whom: it takes some time.
    left: Option<(Instant, u8, [i64; 5])>,
    /// What [`filled`] says, by the set of pictures and the number in it.
    filled: std::collections::HashMap<(u32, u16), Option<Rect>>,
    /// It has to be the original's: of the Dark Tribe, and in a lesson, which speaks of it.
    plain: bool,
    /// The tests want it, while every other option is as in the original.
    #[cfg(test)]
    tried: bool,
}

/// The box as a page: the original's, or one without its controls, which has what is in here.
pub(super) fn page(own: &Container, y: i32, high: i32) -> Container {
    let modern = high != i32::from(own.height);
    Container { y: y as u16, height: high as u16, controls: if modern { Vec::new() } else { own.controls.clone() }, ..own.clone() }
}

/// Everything that is in the box, from its corner on. (A picture is as large as it can be in its
/// place, and stands on the lower end of it.)
fn pieces(n: &Numbers, comma: bool) -> Vec<(Piece, Rect)> {
    let mut all = Vec::new();
    let place = |x: f32, y: f32, w: f32, h: f32| [x - w / 2.0, y, w, h];
    let number = |all: &mut Vec<_>, words: String, font: u8, x: f32, y: f32| all.push((Piece::Number(words, font, false), [x - 30.0, y, 60.0, 18.0]));
    let white = |n: u32| if n == 0 { text::NOTHING } else { text::COUNT };
    let below = |n: i64| match n {
        0 => text::LESS_NOTHING,
        1.. => text::MORE,
        _ => text::LESS,
    };
    for (i, x) in COLUMNS.into_iter().enumerate() {
        let (now, left) = (n.stock(i).0, n.left[i]);
        all.push((Piece::Control(OF_GOODS[i]), place(x, 12.0, 31.0, 27.0)));
        number(&mut all, short(now.into(), comma), text::COUNT, x, 39.0);
        number(&mut all, short(left, comma), below(left), x, 50.0);
    }
    let people = [(settler::CARRIER, n.settlers[0], n.settlers[1].into()), (0, n.beds, n.free_beds), (settler::DIGGER, n.diggers[0], n.diggers[1].into()), (settler::BUILDER, n.builders[0], n.builders[1].into())];
    for (x, (who, count, free)) in COLUMNS.into_iter().zip(people) {
        let picture = if who == 0 { (Piece::Control(OF_BEDS), place(x, 79.0, 32.0, 25.0)) } else { (Piece::Who(who), place(x, 74.0, 32.0, 35.0)) };
        all.push(picture);
        number(&mut all, short(count.into(), comma), text::COUNT, x, 106.0);
        number(&mut all, short(free, comma), below(free), x, 118.0);
    }
    all.push((Piece::Who(settler::PRIEST), place(COLUMNS[4], 74.0, 32.0, 35.0)));
    number(&mut all, short(n.priests.into(), comma), white(n.priests), COLUMNS[4], 106.0);
    let words = [format!("{}%", n.strength[0]), format!("{}%", n.strength[1]), short(n.mana.into(), comma)];
    for ((x, id), words) in NARROW.into_iter().zip(OF_STRENGTH).zip(words) {
        all.push((Piece::Control(id), place(x, 142.0, 18.0, 14.0)));
        all.push((Piece::Number(words, text::COUNT, true), [x + 11.0, 140.0, 48.0, 18.0]));
    }
    let soldiers = [n.levels[0], n.levels[1], n.levels[2], n.captains, n.soldiers()];
    for (i, (x, count)) in SOLDIERS.into_iter().zip(soldiers).enumerate() {
        let who = match i {
            3 => Piece::Who(CAPTAIN),
            4 => Piece::Group,
            _ => Piece::Who(SWORDSMAN + i as u16),
        };
        all.push((who, place(x, 166.0, 32.0, 35.0)));
        number(&mut all, short(count.into(), comma), white(count), x, 198.0);
    }
    let (_, x, rows) = ACROSS;
    all.extend(rows.map(|y| (Piece::Across, [x, y, 176.0, 5.0])));
    let (_, [x, y], long) = UPRIGHT;
    all.push((Piece::Upright, [x, y, 5.0, long]));
    all
}

/// The part of a match's numbers that one place of the box is about, from its corner on: a picture
/// with what is below or beside it. In the order of the hints.
fn places() -> Vec<Rect> {
    let row = |of: [f32; 5], y: f32, h: f32| of.map(|x| [x - 17.5, y, 35.0, h]);
    let narrow = NARROW.map(|x| [x - 10.0, 140.0, 56.0, 18.0]);
    row(COLUMNS, 10.0, 56.0).into_iter().chain(row(COLUMNS, 72.0, 62.0)).chain(narrow).chain(row(SOLDIERS, 164.0, 50.0)).collect()
}

/// The part of a picture of the interface in which there is something: left, top, right, bottom.
fn filled(gfx: &wusel_formats::gfx::GfxFile, image: u16) -> Option<Rect> {
    let i = gfx.image(image.into()).ok()?;
    let wide = i.width.max(1) as usize;
    let there = i.rgba.chunks_exact(4).enumerate().filter(|(_, p)| p[3] > 0).map(|(n, _)| [(n % wide) as f32, (n / wide) as f32]);
    there.map(|[x, y]| [x, y, x + 1.0, y + 1.0]).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
}

/// A picture as large as it can be in `r` (never larger than it is), standing on its lower end.
/// `filled`: only this part of it counts.
fn stand(batch: &mut Batch, (parts, filled): &(Parts, Option<Rect>), r: Rect) {
    let corners = parts.iter().map(|(s, at)| [at[0] + s.offset[0], at[1] + s.offset[1], at[0] + s.offset[0] + s.size[0], at[1] + s.offset[1] + s.size[1]]);
    let whole = corners.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
    let Some([left, top, right, bottom]) = filled.or(whole) else { return };
    let k = (r[2] / (right - left)).min(r[3] / (bottom - top)).min(1.0);
    let from = [r[0] + (r[2] - (right - left) * k) / 2.0, r[1] + r[3] - (bottom - top) * k];
    for (s, at) in parts {
        batch.push_rect(s, [from[0] + (at[0] + s.offset[0] - left) * k, from[1] + (at[1] + s.offset[1] - top) * k, s.size[0] * k, s.size[1] * k], [255; 4]);
    }
}

impl Ui {
    fn wants_modern(&self) -> bool {
        #[cfg(test)]
        if self.overview.tried {
            return !self.overview.plain;
        }
        !self.overview.plain && crate::options::value("overview") != 0
    }

    /// The overview in so much room below the panel: the modern one if it is wanted and fits.
    pub(super) fn overview_high(&self, room: i32) -> i32 {
        if self.wants_modern() && room >= HIGH { HIGH } else { self.container(tables::OVERVIEW).map_or(0, |c| c.height.into()) }
    }

    /// Once per frame, with the pages of the original: the box where it is there, only higher, and
    /// the second view has the rest if that is enough for it.
    pub(super) fn arrange_overview(&mut self) {
        let Some(own) = self.container(tables::OVERVIEW).cloned() else { return };
        let (top, screen) = (i32::from(own.y), self.screen.1.min(u16::MAX.into()) as i32);
        let high = self.overview_high(screen - top);
        if self.wants(Part::Overview) && high != i32::from(own.height) {
            self.lay_as_it_is(tables::OVERVIEW, page(&own, top, high));
            if let Some(view) = self.container(tables::WINDOW).cloned() {
                let left = (screen - top - high).min(view.height.into());
                if left >= VIEW_LEAST {
                    self.lay_as_it_is(tables::WINDOW, Container { y: (top + high) as u16, height: left as u16, ..view });
                }
            }
        }
        self.open_below();
    }

    /// Once per frame, before anything is arranged: whether these people have a modern one.
    pub(super) fn settle_overview(&mut self, g: &Game, player: u8) {
        self.overview.plain = self.script.tutorial_game || g.players.get(usize::from(player).saturating_sub(1)).is_none_or(|p| p.tribe == military::DARK_TRIBE);
    }

    /// Once per frame, when it is known where it is: its numbers, what they mean, and the handle.
    pub(super) fn show_overview(&mut self, g: &Game, s: &Stats, player: u8) {
        self.overview.shown = None;
        let Some(c) = self.page(tables::OVERVIEW).filter(|_| self.is_open(tables::OVERVIEW)) else { return };
        let (at, high) = ([f32::from(c.x), f32::from(c.y)], i32::from(c.height));
        let modern = high == HIGH;
        if modern {
            let pi = usize::from(player).saturating_sub(1);
            let left = self.left_of_goods(g, player);
            let (then, since) = then(|ago| self.history.goods(ago, pi), is_young(g.tick));
            let numbers = Numbers::of(g, s, player, left, then, since);
            let hints = self.overview_hints(&numbers, g, player);
            for ([x, y, w, h], (tip, about)) in places().into_iter().zip(hints) {
                let rect = [at[0] + x, at[1] + y, w, h];
                self.extras.push(Extra { clear: true, tip: Some(tip), about, ..Extra::label(rect, "") });
            }
            self.overview.shown = Some((numbers, at));
            self.follow_hint();
        }
        self.add_handle(at, high, modern);
    }

    /// What is left of the goods of each picture, counted twice a second.
    fn left_of_goods(&mut self, g: &Game, player: u8) -> [i64; 5] {
        const AGAIN: Duration = Duration::from_millis(500);
        if let Some((at, of, left)) = self.overview.left
            && of == player
            && at.elapsed() < AGAIN
        {
            return left;
        }
        let left = GOODS.map(|kinds| kinds.iter().map(|&kind| super::short::left_of(g, player, kind)).sum());
        self.overview.left = Some((Instant::now(), player, left));
        left
    }

    /// The hint that is there says the same as the number, also when that changes below a pointer
    /// that rests.
    fn follow_hint(&mut self) {
        let (x, y) = self.pointer;
        if self.glance.covers(x, y) || self.news.covers(x, y) {
            return;
        }
        // (the one that the pointer was asked for, too)
        let there = self.extras.iter().find(|e| e.tip.is_some() && e.contains(x, y)).filter(|e| e.clear && !e.clickable());
        if let (Some(e), Some((_, _, Some(tip)))) = (there, &mut self.tip) {
            if let Some(new) = &e.tip {
                tip.clone_from(new);
            }
            self.about.clone_from(&e.about);
        }
    }

    /// The small arrow on the lower frame changes between the two, where both have room.
    fn add_handle(&mut self, [x, y]: [f32; 2], high: i32, modern: bool) {
        let screen = self.screen.1 as f32;
        // (the groups below the panel could leave more: what is in its order there stays simple)
        if self.overview.plain || !(cfg!(test) || crate::options::may_open_settings()) || !modern && (screen - y) < HIGH as f32 {
            return;
        }
        let middle = [x + 103.0, (y + high as f32 - 3.5).min(screen - HANDLE[1] / 2.0)];
        let [w, h] = if self.touch { FOR_FINGERS } else { HANDLE };
        // (a finger has more room above it: below are the buttons of the second view)
        let top = if self.touch { middle[1] + HANDLE[1] / 2.0 + 4.0 - h } else { middle[1] - h / 2.0 };
        let (tip, about) = match modern {
            true => (tr!("ui-overview-to-classic"), tr!("ui-overview-to-classic-about")),
            false => (tr!("ui-overview-to-modern"), tr!("ui-overview-to-modern-about")),
        };
        let turn = Local::Turn { key: "overview", to: i32::from(!modern) };
        self.extras.push(Extra { look: Look::Handle { up: modern, at: middle }, tip: Some(tip), about: Some(about), ..Extra::local([middle[0] - w / 2.0, top, w, h], "", turn) });
    }

    /// What each of [`places`] says: its name with every digit, and what is not seen.
    fn overview_hints(&self, n: &Numbers, g: &Game, player: u8) -> Vec<(String, Option<String>)> {
        let language = crate::tr::language();
        let all = |n: i64| exact(n, &language);
        let many = |n: u32| all(n.into());
        let signs = |n: i64| if n > 0 { format!("+{}", all(n)) } else if n == 0 { "±0".into() } else { all(n) };
        let mut out = Vec::new();
        for (i, kinds) in GOODS.into_iter().enumerate() {
            let (now, more) = n.stock(i);
            let name = self.control_name(OF_GOODS[i]);
            let args = |n: i64| [("name", name.clone()), ("all", many(now)), ("n", all(n.abs()))];
            let say = |key: &str, args: &[(&str, String)]| crate::tr::format(key, &args.iter().map(|(k, v)| (*k, v.into())).collect::<Vec<_>>());
            let left = n.left[i];
            let (tip, meaning) = match left {
                1.. => ("ui-overview-left", Some("ui-overview-left-about")),
                0 if now == 0 => ("ui-overview-plain", None),
                0 => ("ui-overview-planned", None),
                _ => ("ui-overview-lacking", Some("ui-overview-lacking-about")),
            };
            // (each kind by itself, those that nobody has or had are left out)
            let one = |(kind, (now, more)): (&u8, &(u32, i64))| match n.since {
                _ if *now == 0 && *more == 0 => None,
                Since::Unknown => Some(format!("{} {}", self.good_name(*kind), many(*now))),
                _ => Some(format!("{} {} ({})", self.good_name(*kind), many(*now), signs(*more))),
            };
            let each: Vec<String> = kinds.iter().zip(&n.goods[i]).filter_map(one).collect();
            let since = match (n.since, more) {
                (Since::Unknown, _) => None,
                (Since::Minutes, 1..) => Some("ui-overview-more"),
                (Since::Minutes, 0) => Some("ui-overview-same"),
                (Since::Minutes, _) => Some("ui-overview-less"),
                (Since::Start, 1..) => Some("ui-overview-more-start"),
                (Since::Start, 0) => Some("ui-overview-same-start"),
                (Since::Start, _) => Some("ui-overview-less-start"),
            };
            let mut about: Vec<String> = meaning.map(|key| say(key, &args(left))).into_iter().collect();
            if kinds.len() > 1 && !each.is_empty() {
                about.push(format!("{}.", each.join(", ")));
            }
            about.extend(since.map(|key| say(key, &args(more))));
            out.push((say(tip, &args(left)), (!about.is_empty()).then(|| about.join(" "))));
        }
        let kept = many(n.kept);
        out.push((tr!("ui-overview-settlers", all = &many(n.settlers[0]), free = &many(n.settlers[1])), Some(tr!("ui-overview-settlers-about", kept = &kept))));
        let beds = many(n.beds);
        let (tip, mut about) = match n.free_beds {
            1.. => (tr!("ui-overview-beds", all = &beds, free = &all(n.free_beds)), tr!("ui-overview-beds-about")),
            0 => (tr!("ui-overview-beds-full", all = &beds), tr!("ui-overview-beds-full-about")),
            _ => (tr!("ui-overview-beds-missing", all = &beds, n = &all(-n.free_beds)), tr!("ui-overview-beds-missing-about")),
        };
        if n.to_come > 0 {
            about += &format!(" {}", tr!("ui-overview-beds-to-come", n = n.to_come, count = &many(n.to_come)));
        }
        out.push((tip, Some(about)));
        out.push((tr!("ui-overview-diggers", all = &many(n.diggers[0]), free = &many(n.diggers[1])), None));
        out.push((tr!("ui-overview-builders", all = &many(n.builders[0]), free = &many(n.builders[1])), None));
        out.push((tr!("ui-overview-priests", all = &many(n.priests)), None));
        let [abroad, home] = self.strength_made_of(g, player);
        let with = |made: Option<String>, most: String| Some(made.map_or(most.clone(), |made| format!("{}. {most}", made.trim_end_matches(['.', '。']))));
        out.push((tr!("ui-overview-abroad", all = n.strength[0]), with(abroad, tr!("ui-overview-most"))));
        out.push((tr!("ui-overview-home", all = n.strength[1]), with(home, tr!("ui-overview-home-most"))));
        out.push((tr!("ui-overview-mana", all = &many(n.mana)), Some(tr!("ui-overview-mana-about"))));
        for (i, count) in n.levels.into_iter().enumerate() {
            out.push((tr!("ui-overview-level", level = i as u32 + 1, all = &many(count)), None));
        }
        out.push((tr!("ui-overview-captains", all = &many(n.captains)), None));
        out.push((tr!("ui-overview-soldiers", all = &many(n.soldiers())), Some(tr!("ui-overview-soldiers-about"))));
        out
    }

    /// What the original calls a picture of its overview.
    fn control_name(&self, id: u16) -> String {
        let control = self.container(tables::OVERVIEW).and_then(|c| c.controls.iter().find(|k| k.id == id));
        // ("Food (total)": without what is in brackets)
        control.map(|k| self.text_id(k.tooltip).split(['(', '（']).next().unwrap_or_default().trim().trim_end_matches(':').to_string()).unwrap_or_default()
    }

    /// What a number of the modern overview counts, to have it at the top right, too.
    pub(super) fn overview_counts(&self, x: f32, y: f32) -> Option<What> {
        let (_, [left, top]) = self.overview.shown.as_ref()?;
        let on = |r: &Rect| (r[0]..r[0] + r[2]).contains(&(x - left)) && (r[1]..r[1] + r[3]).contains(&(y - top));
        let sum = What::from_id;
        match places().iter().position(on)? {
            n @ 0..=2 => Some(What::Good(GOODS[n][0])),
            3 => sum("weapons"),
            4 => sum("food"),
            n @ (5 | 7 | 8) => Some(What::Idle([0, 0, 1, 2][n - 5])),
            6 => sum("beds"),
            9 => Some(What::Trade(settler::PRIEST)),
            10 => sum("offence"),
            11 => sum("defence"),
            12 => sum("mana"),
            16 => Some(What::Trade(CAPTAIN)),
            17 => sum("soldiers"),
            // (soldiers of one level are of three kinds)
            _ => None,
        }
    }

    /// A picture of the interface itself.
    fn own_picture(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, image: Option<u16>) -> (Parts, Option<Rect>) {
        let Some((image, gfx)) = image.zip(sets.get(self.set)) else { return (Vec::new(), None) };
        let filled = *self.overview.filled.entry((self.set, image)).or_insert_with(|| filled(gfx, image));
        (cache.get(device, queue, gfx, image.into(), 0).map(|s| (s, [0.0; 2])).into_iter().collect(), filled)
    }

    /// The picture that a control of the original's overview has, or the good of the player's guise.
    fn overview_picture(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, id: u16) -> (Parts, Option<Rect>) {
        let Some(k) = self.container(tables::OVERVIEW).and_then(|c| c.controls.iter().find(|k| k.id == id)).cloned() else { return Default::default() };
        if let Some((people, what)) = self.guise.zip(self.shown(tables::OVERVIEW, &k, &super::Ctl::default())) {
            let own = cache.icon(gpu, what, people, self.player.saturating_sub(1), false);
            if !own.is_empty() {
                return (own, None);
            }
        }
        self.own_picture(gpu, cache, sets, Some(k.image))
    }

    /// Somebody as sunken into the ground as the other pictures of the overview, with a deep shadow. The
    /// game has those of the trades and of the priest on the page with all of them, and those of the
    /// soldiers on the page of the units that are chosen; what one can click casts a shadow instead.
    fn sunken_image(&self, who: u16) -> Option<u16> {
        /// A picture that is no button.
        const ONLY_SEEN: u8 = 6;
        let soldier = who != settler::PRIEST && military::is_unit(who);
        let page = if soldier { 45 } else { 31 };
        let is = |k: &&wusel_formats::guidat::Control| k.kind == ONLY_SEEN && k.image > 0 && self.is_figure(page, k, who);
        self.container(page)?.controls.iter().find(is).map(|k| k.image)
    }

    /// Somebody of the player's own people, as on the pages of the settlers and the soldiers.
    fn overview_figure(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, who: u16) -> (Parts, Option<Rect>) {
        let image = self.sunken_image(who).or_else(|| self.settler_image(who)).filter(|_| self.guise.is_none());
        match image {
            Some(image) => self.own_picture(gpu, cache, sets, Some(image)),
            None => (self.member_picture(gpu, cache, sets, Member::Settler(who)), None),
        }
    }

    /// The modern overview: the box, and all that is in it.
    pub(super) fn draw_overview(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, all: Rect) {
        self.draw_box(gpu, cache, sets, batch, all);
        let Some((numbers, _)) = self.overview.shown.clone() else { return };
        let comma = wusel_menu::words::has_comma(crate::home::gather::language());
        for (piece, [x, y, w, h]) in pieces(&numbers, comma) {
            let r = [all[0] + x, all[1] + y, w, h];
            match piece {
                Piece::Number(words, font, left) => {
                    let align = if left { Align::Left } else { Align::Center };
                    self.text.draw(gpu.0, gpu.1, &mut cache.atlas, batch, &words, font, r, align, true, false);
                }
                Piece::Control(id) => {
                    let picture = self.overview_picture(gpu, cache, sets, id);
                    stand(batch, &picture, r);
                }
                Piece::Who(who) => {
                    let picture = self.overview_figure(gpu, cache, sets, who);
                    stand(batch, &picture, r);
                }
                Piece::Group => {
                    // (the original's own is a Roman)
                    let own = self.tribe == 0 && self.guise.is_none();
                    let picture = if own { self.overview_picture(gpu, cache, sets, OF_SOLDIERS) } else { self.overview_figure(gpu, cache, sets, SWORDSMAN) };
                    // the one in front is on the right
                    for i in 0..3 {
                        let i = i as f32;
                        stand(batch, &picture, [r[0] - 1.0 + 5.0 * i, r[1] + 1.5 * i, r[2] - 8.0, h - 3.0]);
                    }
                }
                Piece::Across => {
                    if let Some((s, _)) = self.overview_picture(gpu, cache, sets, ACROSS.0).0.first() {
                        batch.push(s, [r[0], r[1]], [255; 4]);
                    }
                }
                Piece::Upright => {
                    if let Some((s, _)) = self.overview_picture(gpu, cache, sets, UPRIGHT.0).0.first() {
                        // (shorter than the original's, with both its ends)
                        let (long, half) = (s.offset[1] + s.size[1], (h / 2.0).floor());
                        batch.push_part(s, [0.0, 0.0, w, half], [r[0], r[1], w, half], [255; 4]);
                        batch.push_part(s, [0.0, long - (h - half), w, h - half], [r[0], r[1] + half, w, h - half], [255; 4]);
                    }
                }
            }
        }
    }

    /// The box of the second view where it is lower than the original's: some lines of its picture
    /// are left out, its frame is whole.
    pub(super) fn draw_lower_view(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, [x, y, w, h]: Rect) {
        const FOOT: f32 = 24.0;
        let Some(own) = self.container(tables::WINDOW) else { return };
        let Some(s) = sets.get(self.set).and_then(|gfx| cache.get(device, queue, gfx, own.background.into(), 0)) else { return };
        batch.push_part(&s, [0.0, 0.0, w, h - FOOT], [x, y, w, h - FOOT], [255; 4]);
        batch.push_part(&s, [0.0, f32::from(own.height) - FOOT, w, FOOT], [x, y + h - FOOT, w, FOOT], [255; 4]);
    }

    /// The handle with the game's own copper arrow, in the frame and on the ground of its panel.
    pub(super) fn draw_handle(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, white: &SpriteRef, middle: [f32; 2], up: bool, lit: bool) {
        /// Those that make one more or less of the chosen trade.
        const ARROWS: [u16; 2] = [1271, 1272];
        /// As large as in the frame without hiding it.
        const ARROW: [f32; 2] = [18.0, 9.0];
        let [w, h] = HANDLE;
        let r = [middle[0] - w / 2.0, (middle[1] - h / 2.0).round(), w, h];
        batch.push_rect(white, [r[0] - 1.0, r[1] - 1.0, w + 2.0, h + 2.0], [0, 0, 0, 200]);
        self.draw_golden(gpu, cache, sets, batch, r);
        let id = ARROWS[usize::from(!up)];
        let image = self.container(30).and_then(|c| c.controls.iter().find(|k| k.id == id)).map(|k| k.image);
        let (parts, filled) = self.own_picture(gpu, cache, sets, image);
        if let (Some((s, _)), Some([left, top, right, bottom])) = (parts.first(), filled) {
            let [wide, high] = ARROW;
            batch.push_part(s, [left, top, right - left, bottom - top], [middle[0] - wide / 2.0, r[1] + (h - high) / 2.0, wide, high], [255; 4]);
        }
        if lit {
            batch.push_rect(white, r, [255, 230, 110, 18]);
            // (the frame shines, two lines of it)
            for by in [0.0, 1.0] {
                outline(batch, white, [r[0] + by, r[1] + by, w - 2.0 * by, h - 2.0 * by], [255, 246, 120, 230]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::edges::WIDTH;
    use super::*;

    #[test]
    fn numbers_are_short() {
        let all = [
            (0, "0"),
            (7, "7"),
            (9_999, "9999"),
            (10_000, "10k"),
            (10_040, "10k"),
            (12_450, "12,4k"),
            (99_999, "99,9k"),
            (100_000, "100k"),
            (124_999, "124k"),
            (999_999, "999k"),
            (1_000_000, "1M"),
            (1_248_900, "1,2M"),
            (88_888_888, "88,8M"),
            (-12, "−12"),
            (-9_999, "−9999"),
            (-12_450, "−12,4k"),
            (-888_800, "−888k"),
        ];
        for (n, words) in all {
            assert_eq!(short(n, true), words, "{n}");
            assert_eq!(short(n, false), words.replace(',', "."), "{n}");
        }
        // whatever there is, it takes no more room than the longest of the draft
        for n in (0..31).map(|n| 1_i64 << n).flat_map(|n| [n - 1, n, -n]) {
            assert!(short(n, true).chars().count() <= 6, "{n}");
        }
    }

    #[test]
    fn every_digit_in_groups() {
        assert_eq!(["de", "en", "zh-Hans", "fr"].map(|l| exact(12_450, l)), ["12.450", "12,450", "12,450", "12\u{a0}450"]);
        assert_eq!([0, 999, 1_000, 1_234_567, -1_250].map(|n| exact(n, "de")), ["0", "999", "1.000", "1.234.567", "−1.250"]);
    }

    #[test]
    fn beds_for_nobody() {
        // as in the pictures of the draft
        assert_eq!(free_beds(820, 625, 0), 195);
        assert_eq!(free_beds(820, 625, 20), 175, "they are still to come");
        assert_eq!(free_beds(820, 820, 0), 0);
        assert_eq!(free_beds(820, 832, 0), -12);
        assert_eq!(free_beds(0, u32::MAX, u32::MAX), -2 * i64::from(u32::MAX));
    }

    #[test]
    fn goods_of_five_minutes_ago() {
        let kept: Vec<Vec<u32>> = (0..16).map(|ago| vec![100 - ago]).collect();
        let of = |n: usize| {
            let kept = &kept;
            move |ago: usize| kept.get(ago).filter(|_| ago < n).map(|v| &v[..])
        };
        assert_eq!(then(of(16), false), (Some(&[95][..]), Since::Minutes));
        assert_eq!(then(of(6), true), (Some(&[95][..]), Since::Minutes));
        // a young match: its beginning
        assert_eq!(then(of(3), true), (Some(&[98][..]), Since::Start));
        assert_eq!(then(of(0), true), (None, Since::Unknown));
        // an old savegame knows nothing of goods
        assert_eq!(then(|_| Some(&[][..]), false), (None, Since::Unknown));
        assert_eq!(then(of(3), false), (None, Since::Unknown));
        assert_eq!(change(&[5, 30], Some(&[9, 18]), 1), (30, 12));
        assert_eq!(change(&[5, 30], Some(&[9, 18]), 0), (5, -4));
        assert_eq!(change(&[5, 30], None, 1), (30, 0));
    }

    #[test]
    fn soldiers_and_sums() {
        let n = Numbers { levels: [120, 80, 40], captains: 3, priests: 8, goods: [vec![], vec![], vec![], vec![], vec![(40, 3), (31, -6), (25, 1)]], ..Numbers::default() };
        assert_eq!(n.soldiers(), 243);
        assert_eq!(n.stock(4), (96, -2));
        assert_eq!(n.stock(0), (0, 0));
    }

    /// The numbers of the draft, from a small match to more than there will ever be.
    fn drafts() -> Vec<Numbers> {
        let of = |goods: [(u32, i64); 5], [settlers, beds, diggers, builders]: [(u32, i64); 4], priests, strength, mana, levels, captains| Numbers {
            goods: goods.map(|(now, _)| vec![(now, 0)]),
            left: goods.map(|g| g.1),
            since: Since::Minutes,
            settlers: [settlers.0, settlers.1 as u32],
            beds: beds.0,
            free_beds: beds.1,
            diggers: [diggers.0, diggers.1 as u32],
            builders: [builders.0, builders.1 as u32],
            priests,
            strength,
            mana,
            levels,
            captains,
            ..Numbers::default()
        };
        vec![
            of([(39, 0), (46, 0), (0, 0), (0, 0), (32, 0)], [(39, 39), (60, 16), (5, 5), (5, 5)], 0, [50, 100], 0, [18, 0, 0], 1),
            of([(7638, 1427), (5291, -1983), (3407, -264), (6852, 735), (9164, 1078)], [(8917, 1264), (9485, 563), (372, 58), (694, 183)], 276, [150, 125], 9731, [2741, 1987, 4356], 148),
            of([(9999, 9999), (9999, -9999), (9999, 9999), (9999, -9999), (9999, 9999)], [(9999, 8888); 4], 9999, [150, 125], 9999, [9999; 3], 9999),
            of([(388_800, 12_400), (244_400, -24_400), (100_500, 3100), (288_800, 0), (999_900, -88_800)], [(248_900, 12_450), (276_500, 27_595), (12_600, 0), (24_800, 3120)], 2600, [150, 125], 128_000, [88_800, 64_400, 99_900], 1250),
            of([(0, -12_400), (0, -88_888), (0, -88_888), (0, 88_888), (0, -24_400)], [(288_895, 0), (276_500, -88_888), (88_888, 0), (88_888, 0)], 88_888, [150, 125], 999_900, [88_888; 3], 888),
            of([(8_888_800, 888_800), (8_888_800, -888_800), (8_888_800, 888_800), (8_888_800, -888_800), (8_888_800, 888_800)], [(1_248_900, 888_800), (8_888_800, -888_800), (888_800, 888_800), (888_800, 888_800)], 888_800, [150, 125], 8_888_800, [888_800; 3], 888_800),
        ]
    }

    /// Measured with the letters as they are drawn, shadows included: no number, picture or line of the
    /// box lies on another one or on the frame.
    #[test]
    fn nothing_touches() {
        const SHADOW: f32 = 2.0;
        // (the thin golden line of the frame ends here)
        const INNER: Rect = [11.0, 8.0, 186.0, 211.0];
        let mut letters = crate::text::TextRenderer::new().unwrap();
        for (i, n) in drafts().iter().enumerate() {
            for comma in [true, false] {
                let mut all: Vec<(String, Rect)> = Vec::new();
                for (piece, [x, y, w, h]) in pieces(n, comma) {
                    let r = match &piece {
                        Piece::Number(words, font, left) => {
                            let (wide, high) = (letters.line_width(words, *font), crate::text::TextRenderer::line_height(*font));
                            assert!(words.chars().all(|c| !words.is_empty() && !c.is_whitespace()), "{words:?}");
                            let left = if *left { x } else { x + (w - wide) / 2.0 };
                            // (a digit is not as high as its line)
                            [left, y + (h - high) / 2.0 + 2.0, wide + SHADOW, high - 4.0 + SHADOW]
                        }
                        _ => [x, y, w, h],
                    };
                    all.push((format!("{piece:?}"), r));
                }
                for (j, (name, a)) in all.iter().enumerate() {
                    let inside = a[0] >= INNER[0] && a[1] >= INNER[1] && a[0] + a[2] <= INNER[0] + INNER[2] && a[1] + a[3] <= INNER[1] + INNER[3];
                    assert!(inside, "match {i}: {name} {a:?} is on the frame");
                    for (other, b) in &all[j + 1..] {
                        let apart = a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1];
                        assert!(apart, "match {i}: {name} {a:?} lies on {other} {b:?}");
                    }
                }
            }
        }
    }

    /// Every place has its hint, and none lies on another.
    #[test]
    fn a_hint_for_every_place() {
        let all = places();
        assert_eq!(all.len(), 18);
        for (i, a) in all.iter().enumerate() {
            assert!(a[0] >= 0.0 && a[0] + a[2] <= WIDTH && a[1] + a[3] <= HIGH as f32);
            assert!(all[i + 1..].iter().all(|b| a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1]), "{i}: {a:?}");
        }
    }

    /// With the installed game: every people has all figures of the overview sunken into the ground.
    #[test]
    fn no_figure_is_a_button() {
        let Some(dir) = wusel_formats::install::find() else { return };
        let rules = wusel_game::rules::Rules::load(&dir, false).unwrap();
        for tribe in [0, 1, 2, 4] {
            let ui = Ui::new(&dir, tribe, rules.names()).unwrap();
            let who = [settler::CARRIER, settler::DIGGER, settler::BUILDER, settler::PRIEST, SWORDSMAN, SWORDSMAN + 1, SWORDSMAN + 2, CAPTAIN];
            let all: Vec<u16> = who.iter().map(|w| ui.sunken_image(*w).unwrap_or_else(|| panic!("tribe {tribe}: nobody of type {w}"))).collect();
            assert!(all.iter().enumerate().all(|(i, a)| !all[..i].contains(a)), "tribe {tribe}: {all:?}");
        }
    }

    /// With the installed game: the modern overview is there where it has room, nothing leaves the
    /// window, and the handle changes between the two.
    #[test]
    fn as_high_as_there_is_room() {
        let Some(dir) = wusel_formats::install::find() else { return };
        let Ok(map) = wusel_formats::map::MapFile::open(&dir.join("Map/Campaign/roman01.map")) else { return };
        let rules = std::sync::Arc::new(wusel_game::rules::Rules::load(&dir, false).unwrap());
        let g = Game::from_map(&map, rules).unwrap();
        let sound = crate::audio::Settings::default();
        for tribe in [0, 1, 2, 4] {
            for touch in [false, true] {
                // which one, how high the second view is, and whether there is a handle
                let screens = [((1280, 720), None, 0, false), ((1366, 768), Some(168), 0, false), ((1600, 829), Some(168), 0, false), ((1600, 830), Some(230), 0, true), ((1600, 900), Some(230), 0, true), ((1280, 1024), Some(230), 194, true), ((1920, 1080), Some(230), 250, true), ((3840, 2160), Some(230), 256, true)];
                for (screen, box_high, view, handle) in screens {
                    let about = format!("tribe {tribe}, touch {touch}, {screen:?}");
                    let mut ui = Ui::new(&dir, tribe, g.rules().names()).unwrap();
                    (ui.screen, ui.touch) = (screen, touch);
                    let frame = |ui: &mut Ui, on: i32| {
                        crate::options::EVERY.set(Some(on));
                        ui.fit_window();
                        ui.update(&g, 1, &sound);
                        crate::options::EVERY.set(None);
                    };
                    let high = |ui: &Ui, c: usize| ui.page(c).filter(|_| ui.is_open(c)).map(|p| (i32::from(p.y), i32::from(p.height)));
                    let turn = |ui: &Ui| ui.extras.iter().find_map(|e| if let Some(Local::Turn { key: "overview", to }) = e.local { Some((e.rect, to)) } else { None });
                    // (every option at 0: the original's overview and its second view)
                    frame(&mut ui, 0);
                    let classic = high(&ui, tables::OVERVIEW);
                    assert_eq!(classic, box_high.map(|_| (600, 168)), "{about}");
                    assert_eq!(turn(&ui).map(|t| t.1), handle.then_some(1), "{about}");
                    assert!(ui.overview.shown.is_none());
                    ui.overview.tried = true;
                    frame(&mut ui, 0);
                    assert_eq!(high(&ui, tables::OVERVIEW), box_high.map(|h| (600, h)), "{about}");
                    assert_eq!(high(&ui, tables::WINDOW), (view > 0).then_some((830, view)), "{about}");
                    assert_eq!(turn(&ui).map(|t| t.1), handle.then_some(0), "{about}");
                    assert_eq!(ui.overview.shown.is_some(), box_high == Some(230), "{about}");
                    if let Some([_, y, _, h]) = ui.window_rect() {
                        assert!(y > 830 && y + h < screen.1, "{about}");
                    }
                    for e in ui.extras.iter().filter(|e| e.rect[1] >= 600.0) {
                        assert!(e.rect[1] + e.rect[3] <= screen.1 as f32 + 4.0, "{about}: {:?}", e.rect);
                    }
                    // the buttons of the second view can still be pressed
                    for k in ui.page(tables::WINDOW).filter(|_| view > 0).map(|p| p.controls.clone()).unwrap_or_default() {
                        let y = high(&ui, tables::WINDOW).unwrap().0 as f32 + f32::from(k.y + k.height / 2);
                        let x = f32::from(k.x + k.width / 2);
                        assert!(!ui.extras.iter().any(|e| e.clickable() && e.contains(x, y)), "{about}: button {}", k.id);
                    }
                    // back again
                    ui.overview.tried = false;
                    frame(&mut ui, 0);
                    assert_eq!(high(&ui, tables::OVERVIEW), classic, "{about}");
                }
            }
        }
    }
}
