// SPDX-License-Identifier: GPL-3.0-or-later

//! The page on which somebody chooses a game (kind `games`): the same whatever the menu looks like,
//! and with a theme and a ground of its own, for it belongs to none of the games. It looks like our
//! website: the town with our name, below it a board for each game with its own name on it, and a bar
//! along the lower edge. The board of a game that is not here says where one can buy it.

use crate::usual::{front::wide, held};
use std::{borrow::Cow, sync::LazyLock};
use wusel_input::{action::Action, draw::Image};
use wusel_ui::{
    draw::Pic,
    files,
    geom::Sides,
    node::*,
    packed::{self, Picture},
    page::*,
    screen::Room,
    theme::{Role, Theme},
};

/// The kind of the page.
pub const KIND: &str = "games";

pub fn theme() -> &'static Theme {
    static THEME: LazyLock<Theme> = LazyLock::new(|| {
        let mut t = Theme::default();
        // our own file belongs to the program: a mistake shows in the tests
        if let Err(e) = t.read(include_str!("choice.theme")) {
            log::error!("the theme of the page with the games, {e}");
        }
        t
    });
    &THEME
}

/// Its letters.
pub fn fonts() -> [(String, Cow<'static, [u8]>); 2] {
    [
        ("choice-names".into(), Cow::Borrowed(include_bytes!("../../wusel-skin-village/assets/Alegreya-ExtraBold.ttf"))),
        ("choice-text".into(), Cow::Borrowed(include_bytes!("../../wusel-skin-village/assets/AlegreyaSans-Medium.ttf"))),
    ]
}

/// The town with our name, above the boards: as wide as the window, and at its lower edge as dark as the ground. It is
/// the picture of our website; `signs/town.webp` is made of that one.
/// (Large, and nobody comes back here soon.)
const TOWN: &str = "once.choice.town";
/// So high it is for its width, and so far down the letters of the name begin and end.
const SHAPE: f32 = 836.0 / 1920.0;
const NAME: (f32, f32) = (0.52, 0.8);
/// What lies behind the page: one dark colour. (Larger than what shares a picture with others on the card: stretched over a
/// window the edges of a small one have the colours of its neighbours.)
const DARK: &str = "choice.dark";

pub fn files() -> [(String, Cow<'static, [u8]>); 3] {
    [
        (TOWN.into(), Cow::Borrowed(include_bytes!("../signs/town.webp"))),
        (format!("{TOWN}.tiny"), Cow::Borrowed(include_bytes!("../signs/town.tiny.webp"))),
        (DARK.into(), Cow::Borrowed(include_bytes!("../signs/dark.webp"))),
    ]
}

/// The boards, the one to buy a game, and the bar: slate in a wooden frame, as on our website.
pub fn boards() -> Vec<(Pic, Picture)> {
    let all: [(&str, &[u8]); 6] = [
        ("board", include_bytes!("../signs/board.webp")),
        ("board-lit", include_bytes!("../signs/board-lit.webp")),
        ("board-chosen", include_bytes!("../signs/board-chosen.webp")),
        ("buy", include_bytes!("../signs/buy.webp")),
        ("buy-lit", include_bytes!("../signs/buy-lit.webp")),
        ("bar", include_bytes!("../signs/bar.webp")),
    ];
    let read = |(name, file): (&str, &[u8])| match files::decode(file) {
        Ok((w, h, rgba)) => Some((format!("choice.{name}"), Image { w, h, rgba })),
        Err(e) => {
            log::error!("the board {name}: {e}");
            None
        }
    };
    packed::all(&all.into_iter().filter_map(read).collect::<Vec<_>>(), 2)
}

/// The pixels of the picture (width, height, RGBA), for as long as there is nothing else behind the
/// pages of a menu; [`wusel_ui::files::cut_pixels`] gives them the shape of a window. On a phone it
/// takes a tenth of a second to read them.
pub fn land() -> Option<(u32, u32, Vec<u8>)> {
    wusel_ui::files::decode(include_bytes!("../signs/land.webp")).inspect_err(|e| log::error!("the land behind the pages: {e}")).ok()
}

/// The town belongs to the page ([`Page::about`]); one without it has the plain ground.
pub fn with_town(mut page: Page) -> Page {
    page.about = Some(About { pic: Some(TOWN.into()), ..About::default() });
    page
}

pub fn has_town(page: &Page) -> bool {
    let town = Pic::from(TOWN);
    page.about.as_ref().is_some_and(|a| a.pic == Some(town))
}

pub fn ground() -> &'static str {
    DARK
}

/// What has to be there when the page opens, by its name.
pub fn first(page: &Page) -> Vec<String> {
    has_town(page).then(|| TOWN.to_string()).into_iter().collect()
}

/// Our own sign for a game (`s2`), a WebP file, if its files have no name to show: a number, and beside it something the game
/// is known for.
pub fn drawing(game: &str) -> Option<&'static [u8]> {
    Some(match game {
        "s1" => include_bytes!("../signs/s1.webp"),
        "s2" => include_bytes!("../signs/s2.webp"),
        "s3" => include_bytes!("../signs/s3.webp"),
        "s4" => include_bytes!("../signs/s4.webp"),
        "wl" => include_bytes!("../signs/wl.webp"),
        _ => return None,
    })
}

/// What the map does while the mouse pulls it to the right: it goes with the mouse, or against it. Width, height and pixels.
pub fn drag(with: bool) -> Option<(u32, u32, Vec<u8>)> {
    let file: &[u8] = if with { include_bytes!("../signs/drag-with.webp") } else { include_bytes!("../signs/drag-against.webp") };
    wusel_ui::files::decode(file).inspect_err(|e| log::error!("a picture of the map: {e}")).ok()
}

/// The pixels of [`sign`]: width, height, straight sRGB with alpha. `here`: the game is installed;
/// the sign of another one is grey and faint.
pub fn drawn_sign(game: &str, here: bool) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h, mut rgba) = wusel_ui::files::decode(drawing(game)?).inspect_err(|e| log::error!("the sign of {game}: {e}")).ok()?;
    if !here {
        for p in rgba.chunks_exact_mut(4) {
            let grey = (u32::from(p[0]) * 3 + u32::from(p[1]) * 6 + u32::from(p[2])) / 10;
            for c in &mut p[..3] {
                *c = ((u32::from(*c) + 2 * grey) / 3) as u8;
            }
            p[3] = (u32::from(p[3]) * 55 / 100) as u8;
        }
    }
    Some((w, h, rgba))
}

/// Around the boards and between them.
const GAP: f32 = 18.0;
/// The frame of a board, and some air.
const RIM: (f32, f32) = (34.0, 28.0);
/// No board with a name alone is lower.
const LEAST: f32 = 190.0;
/// The place for "Buy now".
const BUY: f32 = 110.0;
/// A board that has it is not narrower, so that the words fit.
const NARROW: f32 = 270.0;

/// The same at the sides of a board so wide.
fn side(each: f32) -> f32 {
    if each < 340.0 { 22.0 } else { RIM.0 }
}

/// How high a line of these letters is.
fn line(r: Role) -> f32 {
    let t = &theme().texts[r as usize];
    (t.size * t.line).ceil()
}

/// The part of the page with things to press.
fn items<'a>(page: &'a Page, slot: &str) -> &'a [Item] {
    if let Some(Body::Items(l)) = page.part(slot) { &l.items } else { &[] }
}

/// A game that is here: nothing but its name as it writes it itself.
fn here(i: &Item, chosen: bool, high: f32) -> Node {
    let said = !i.note.is_empty();
    let left = high - 2.0 * RIM.1 - if said { 34.0 } else { 0.0 };
    let mut kids = vec![match i.pic {
        Some(p) => picture(p, 100.0, left.min(250.0)).fitted(Fit::Whole).wide(),
        None => title(&i.name).lines(2).centered().wide(),
    }];
    if said {
        kids.push(note(&i.note).lines(1).centered().wide());
    }
    let inside = column(kids).gap(4.0).align(Align::Stretch, Align::Center);
    held(i, press(i.id, inside)).look("board").chosen(chosen).help(&i.help).pad(RIM.0, RIM.1)
}

/// How high the way to the files is on a board so wide, and how many lines its words have.
fn way(i: &Item, each: f32, finger: f32) -> (f32, u16) {
    let lines = (wide(&i.note, Role::Note, theme()) / (each - 2.0 * side(each) - 24.0).max(1.0)).ceil().clamp(1.0, 3.0);
    ((lines * line(Role::Note) + 10.0).max(finger), lines as u16)
}

/// How high such a board is at least.
fn needs(i: &Item, each: f32, finger: f32) -> f32 {
    14.0 + line(Role::Title) + 2.0 + BUY + 2.0 + way(i, each, finger).0 + 8.0
}

/// One that is not: its name in our letters, where it is sold, and the way to its files for whoever has it.
fn missing(i: &Item, buy: Option<&Item>, (each, high): (f32, f32), finger: f32) -> Node {
    let name = title(&i.name).lines(1).centered().wide();
    let mut kids = vec![column(vec![name]).align(Align::Stretch, Align::Center).fill()];
    if let Some(b) = buy {
        let mut words = vec![title(&b.name).times(0.9).lines(1).centered().wide()];
        if !b.note.is_empty() {
            words.push(note(&b.note).lines(1).centered().wide());
        }
        let words = column(words).gap(0.0).align(Align::Stretch, Align::Center);
        kids.push(held(b, press(b.id, words)).look("buy").help(&b.help).height(Len::Units(BUY.max(finger))).most(420.0, 0.0).wide().own(Align::Center));
    }
    // (a place for a finger has air of its own around the words)
    let (way_high, lines) = way(i, each, finger);
    let words = column(vec![note(&i.note).lines(lines).centered().wide()]).align(Align::Stretch, Align::Center);
    kids.push(held(i, press(i.id, words)).look("way").help(&i.help).height(Len::Units(way_high)).wide());
    let spare = high - needs(i, each, finger);
    let rim = Sides { left: side(each), top: 14.0 + (spare * 0.3).min(8.0), right: side(each), bottom: 8.0 + (spare * 0.5).min(14.0) };
    column(kids).gap(2.0 + (spare * 0.1).clamp(0.0, 8.0)).align(Align::Stretch, Align::End).look("board").rim(rim)
}

/// How the boards stand.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stand {
    columns: usize,
    each: f32,
    high: f32,
    fits: bool,
}

/// How many boards stand side by side, and how high each is: so that the names on them are as large as they can be. One line
/// is calmer than several, and a line that is not full looks as if something were missing. `least`: how high a board of this width
/// has to be; `narrow`: how wide each has to be.
fn stands(n: usize, (w, h): (f32, f32), narrow: f32, least: impl Fn(f32) -> f32) -> Stand {
    let n = n.max(1);
    let of = |columns: usize| {
        let lines = n.div_ceil(columns) as f32;
        let each = (w + GAP) / columns as f32 - GAP;
        let least = least(each);
        let high = ((h + GAP) / lines - GAP).min(each * 0.86).max(least);
        let all = lines * (high + GAP) - GAP;
        let fits = all <= h + 1.0;
        let name = (each - 2.0 * side(each)).min((high - 2.0 * RIM.1) * 2.0);
        // (what one has to scroll for is worth less, and words that are cut are worth nothing)
        let worth = name * if fits { 1.0 } else { 0.5 } * if lines == 1.0 { 1.35 } else { 1.0 } * if each < narrow { 0.1 } else { 1.0 };
        (Stand { columns, each, high, fits }, worth)
    };
    let mut best = of(n);
    for columns in (1..n).rev().filter(|c| n.is_multiple_of(*c) || n > 4) {
        let next = of(columns);
        if next.1 > best.1 {
            best = next;
        }
    }
    best.0
}

/// Along the lower edge: what else there is to do, and which version this is; `back`: the way back, if it has no place above.
fn bar(page: &Page, room: &Room, edge: f32, back: Option<Node>) -> (Node, f32) {
    let high = theme().target.max(room.finger);
    let (more, news) = (items(page, "more"), items(page, "news"));
    let quiet = |i: &Item| {
        let mut kids: Vec<Node> = i.sign.map(|s| sign(s, 28.0)).into_iter().collect();
        kids.push(label(&i.name).lines(1));
        let look = if i.rank == Rank::Main { "newer" } else { "way" };
        held(i, press(i.id, row(kids).gap(10.0))).look(look).help(if i.help.is_empty() { &i.note } else { &i.help }).least(0.0, high)
    };
    let told = |i: &Item| {
        if i.rank == Rank::Main {
            return quiet(i);
        }
        let word = row(vec![note(&i.name).lines(1)]);
        held(i, press(i.id, word)).look("way").help(&i.help).least(0.0, high)
    };
    let needs = |i: &Item| wide(&i.name, Role::Label, theme()) + 28.0 + 10.0 + 28.0 + GAP;
    let line = more.iter().chain(news).map(needs).sum::<f32>() + if back.is_some() { high + GAP } else { 0.0 };
    let left = row(back.into_iter().chain(more.iter().map(quiet)).collect()).gap(GAP);
    let right = row(news.iter().map(told).collect()).gap(GAP);
    let (kids, lines) = match line > room.w - 2.0 * edge && !news.is_empty() && !more.is_empty() {
        true => (column(vec![left.own(Align::Center), right.own(Align::Center)]).gap(0.0).align(Align::Stretch, Align::Center), 2.0),
        false => (row(vec![left, space().wide(), right]), 1.0),
    };
    let all = lines * high + 18.0;
    (kids.wide().height(Len::Units(all)).look("foot").pad(edge, 7.0).bleed(), all)
}

pub fn arrange(page: &Page, room: &Room) -> Node {
    let low = room.h < 780.0;
    let edge = if low || room.w < 1000.0 { 16.0 } else { 40.0 };
    let (games, shops) = (items(page, "main"), items(page, "shops"));
    let (n, finger) = (games.len(), room.finger);
    let (screen, across) = (room.screen, room.w - 2.0 * edge);
    let lacking = |i: &&Item| i.sign == Some(Sign::Lock);
    let least = |each: f32| games.iter().filter(lacking).map(|i| needs(i, each, finger)).fold(LEAST, f32::max);
    let narrow = if games.iter().any(|i| lacking(&i)) { NARROW } else { 0.0 };
    let square = 60f32.max(finger);
    let back = || {
        let word = page.back.as_ref()?;
        Some(icon_button(BACK, Sign::Left, word).key(Action::Back).hint_over().width(Len::Units(square)).height(Len::Units(square)))
    };
    let (mut foot, mut foot_high) = bar(page, room, edge, None);
    // (some pixels are lost where sizes are made even)
    let below = |top: f32, foot: f32| room.h - foot - top - 2.0 * GAP - 4.0;

    let mut layers = Vec::new();
    let mut top = 0.0;
    let mut stand = None;
    if has_town(page) {
        // the town is as wide as the window. Where that is a flat one its upper part is cut off, but never the name
        let high = screen.w * SHAPE;
        let smallest = (NAME.1 - NAME.0) * high;
        let one = ((across + GAP) / n.max(1) as f32 - GAP) * 0.8;
        let wished = one.min(430.0).max(least((across + GAP) / n.max(1) as f32 - GAP));
        let shown = (NAME.1 * high).min(below(0.0, foot_high) - wished - screen.y).max(smallest);
        let s = stands(n, (across, below(shown + screen.y, foot_high)), narrow, least);
        if s.fits {
            let cut = (NAME.1 * high - shown) / high;
            // (it goes on behind the boards)
            layers.push(picture(TOWN, 100.0, (1.0 - cut) * high + screen.y).part(0.0, cut, 1.0, 1.0 - cut).wide().bleed().anchor(0.0, 0.0));
            layers.extend(back().map(|b| column(vec![b]).pad(edge * 0.6, edge * 0.6).anchor(0.0, 0.0)));
            (top, stand) = (shown + screen.y, Some(s));
        } else {
            // very large letters, or a very small window: the games come first
            (foot, foot_high) = bar(page, room, edge, back());
        }
    } else {
        let name = title(&page.title).lines(1).centered().wide();
        let head = vec![back().unwrap_or_else(|| space().width(Len::Units(square))), name, space().width(Len::Units(square))];
        layers.push(row(head).gap(8.0).pad(edge * 0.6, 8.0).wide().anchor(0.0, 0.0));
        top = square.max(line(Role::Title)) + 16.0;
    }
    let left = below(top, foot_high);
    let s = stand.unwrap_or_else(|| stands(n, (across, left), narrow, least));

    let chosen = if let Some(Body::Items(l)) = page.part("main") { l.chosen } else { None };
    let game = |(n, i): (usize, &Item)| {
        let node = if lacking(&i) { missing(i, shops.iter().find(|b| b.badge == i.badge), (s.each, s.high), finger) } else { here(i, chosen == Some(n), s.high) };
        node.wide().height(Len::Units(s.high))
    };
    let list = if let Some(Body::Items(l)) = page.part("main") { l.id } else { Id::NONE };
    let all = grid(100.0, s.columns, games.iter().enumerate().map(game).collect()).gap(GAP).id(list).wide();
    let boards = match s.fits {
        true => column(vec![all]).align(Align::Stretch, Align::Center),
        false => column(vec![scroll(page.id.at(1), all).fill()]).align(Align::Stretch, Align::Start),
    };
    layers.push(column(vec![space().height(Len::Units(top)), boards.pad(edge, 0.0).fill(), foot]).gap(GAP).align(Align::Stretch, Align::Start).fill());
    // (what one presses lies over what one looks at)
    stack(layers).fill()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_theme_can_be_read() {
        Theme::default().read(include_str!("choice.theme")).unwrap();
    }

    /// The ground goes on where the town ends, and the letters on it are light.
    #[test]
    fn the_town_ends_in_the_ground() {
        let all = files();
        assert_eq!([&*all[0].0, &*all[1].0, &*all[2].0], ["once.choice.town", "once.choice.town.tiny", "choice.dark"]);
        let (w, h, town) = wusel_ui::files::decode(&all[0].1).unwrap();
        assert!((h as f32 / w as f32 - SHAPE).abs() < 0.001);
        let dark = wusel_ui::files::decode(&all[2].1).unwrap().2;
        assert!(dark[..3].iter().all(|c| *c < 40) && dark.len() as u32 / 4 > packed::SMALL * packed::SMALL);
        for x in (0..w).step_by(16) {
            let at = (((h - 2) * w + x) * 4) as usize;
            assert!((0..3).all(|i| town[at + i].abs_diff(dark[i]) < 6), "{x}: {:?}", &town[at..at + 3]);
        }
        // (what stands behind the pages meanwhile has the shape of the window)
        let land = land().unwrap();
        let shapes = [(1920, 1080), (2400, 1080), (1080, 2400)].map(|s| wusel_ui::files::cut_pixels(&land, s));
        assert_eq!(shapes.map(|s| (s.0, s.1)), [(1920, 1080), (2400, 1080), (486, 1080)]);
        assert_eq!(boards().len(), 6);
    }

    /// Four beside each other in a wide window, below each other on a phone held upright, and where nothing fits one scrolls.
    #[test]
    fn the_boards_are_as_large_as_they_can_be() {
        let of = |n, space| stands(n, space, NARROW, |each| if each < 400.0 { 260.0 } else { 236.0 });
        for (n, space, columns) in [(4, (1840.0, 420.0), 4), (4, (1360.0, 480.0), 4), (4, (1400.0, 620.0), 2), (4, (750.0, 1300.0), 1), (5, (1840.0, 420.0), 5), (1, (1840.0, 420.0), 1)] {
            let s = of(n, space);
            assert!(s.columns == columns && s.fits && s.high >= 236.0, "{n} {space:?}: {s:?}");
        }
        let s = of(4, (928.0, 350.0));
        assert!(s.columns == 2 && !s.fits, "{s:?}");
    }

    #[test]
    fn every_game_has_a_sign_and_all_are_alike() {
        let sizes: Vec<_> = ["s1", "s2", "s3", "s4", "wl"].map(|g| wusel_ui::files::size(drawing(g).unwrap()).unwrap()).into();
        assert!(sizes.iter().all(|s| *s == sizes[0] && s.0 >= 800), "{sizes:?}");
        let (there, not) = (drawn_sign("s2", true).unwrap(), drawn_sign("s2", false).unwrap());
        let sum = |p: &[u8]| p.iter().skip(3).step_by(4).map(|a| u64::from(*a)).sum::<u64>();
        assert!(sum(&not.2) < sum(&there.2));
        assert!(drawing("s9").is_none());
    }
}
