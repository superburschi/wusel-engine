// SPDX-License-Identifier: GPL-3.0-or-later

//! The menus of Settlers IV: a mossy board in a golden frame before rocks, its title in a
//! cartouche, and the red stones that lead on and back.
//!
//! The game has one picture of 800 by 600 for every page. All of them have the same board, whose
//! moss repeats itself every 324 pixels: cut in the middle, it is as wide as any screen. Where words
//! stand on it, on every page but the first, it is calmer than in the game (see [`moss`]).
//!
//! Players who have the HD patch in their game's folder have the same pictures twice as fine or
//! finer: with them the pages are sharp on large screens.

use crate::{
    art::{self, Cut, Fade},
    board::{self, Ground, Pieces, Start},
    moss::{self, Part},
};
use std::path::{Path, PathBuf};
use wusel_formats::gfx::GfxFile;
use wusel_formats_hd::{folder::{HdFolder, Size}, pak::Pak};
use wusel_input::{action::Action, draw::Image};
use wusel_menu::usual;
use wusel_ui::{
    draw::{Cmd, List, Pic},
    geom::Rect,
    node::*,
    page::*,
    party,
    screen::Room,
    theme::{Plate, Role, Theme},
};

pub const THEME: &str = include_str!("iv.theme");

/// Pixels of the board that is repeated.
const TILE: u32 = 324;
/// Of the left end and the right end.
const LEFT: u32 = 250;
const RIGHT: u32 = 240;
/// Over so many pixels one passes over into the next.
const JOINT: u32 = 40;
/// The highest and lowest line anything may stand on, and how far from the sides.
const TOP: f32 = 90.0;
const LOW: f32 = 548.0;
const SIDE: f32 = 72.0;
/// How far to the right the heroes of the start page reach.
const HEROES: f32 = 616.0;
/// Where the board has nothing but moss.
const MOSS: Cut = Cut(90, 118, 620, 360);
/// Where the plate with the stones is cut out, from the right and from the top.
const PLATE: (f32, f32, f32, f32) = (308.0, 490.0, 246.0, 110.0);

/// The ends of the cartouche and of the plate, between which they can be longer.
const TITLE: (u32, u32) = (110, 116);
const PLATE_ENDS: (u32, u32) = (84, 78);

/// Pixels of our own name at the foot of the first page.
const NAME: (u32, u32) = (480, 74);
/// Of the name of the HD patch and its author at the other side.
const HD: (u32, u32) = (1092, 74);

/// The stone that says what friends see of whoever plays.
const SEEN: usize = 27;

/// Pieces that are stretched where the screen has another shape.
pub const STRETCHED: [&str; 8] =
    ["iv.ground", "iv.left", "iv.right", "iv.calm-ground", "iv.calm-left", "iv.calm-right", "iv.title-mid", "iv.plate-mid"];

/// The figures that stand on some pages: name, picture, which part of it.
const FIGURES: [(&str, usize, Cut); 3] = [
    ("iv.heroes", 44, Cut(64, 24, 552, 528)),
    ("iv.boy", 47, Cut(36, 24, 226, 525)),
    ("iv.boy-shows", 46, Cut(36, 24, 384, 525)),
];

/// What stands before the entries of the start page: name of the entry, of the piece, its number in
/// the set of the Mission CD if it is from there, and in the first one.
const SIGNS: [(&str, &str, Option<usize>, usize); 9] = [
    ("tutorial", "iv.menu.tutorial", Some(42), 71),
    ("single", "iv.menu.single", None, 24),
    ("online", "iv.menu.online", None, 315),
    ("continue", "iv.menu.continue", None, 67),
    ("saves", "iv.menu.saves", Some(23), 77),
    ("extras", "iv.menu.support", Some(43), 69),
    ("options", "iv.menu.options", None, 248),
    ("editor", "iv.menu.editor", None, 140),
    ("quit", "iv.menu.quit", None, 19),
];

/// The same for whoever arranges them.
const MARKS: [(&str, &str); 9] = {
    let mut all = [("", ""); 9];
    let mut n = 0;
    while n < 9 {
        all[n] = (SIGNS[n].0, SIGNS[n].1);
        n += 1;
    }
    all
};

/// The files of the start pages are there. (In the Gold Edition they lie in an archive, and nobody may have looked into that yet:
/// it would seem as if this game had no menu, and that of another one would be made.)
pub fn is_there(folder: &Path) -> bool {
    wusel_formats::install::prepare_archives(folder);
    GfxFile::open(&folder.join("Gfx"), 0).is_ok_and(|g| g.len() >= 320)
}

/// Where the pictures come from: the game itself, or the HD patch in its folder.
struct Source {
    set: GfxFile,
    fine: Option<Pak>,
}

impl Source {
    fn open(folder: &Path, fine: bool) -> Result<Source, String> {
        Source::of(folder, 0, fine)
    }

    /// Another set of pictures than that of the menus.
    fn of(folder: &Path, number: u32, fine: bool) -> Result<Source, String> {
        let set = GfxFile::open(&folder.join("Gfx"), number).map_err(|e| e.to_string())?;
        let of = |f: HdFolder| f.pak(number, Size::Full, false, None).or_else(|_| f.pak(number, Size::Lite, false, None)).ok();
        Ok(Source { set, fine: fine.then(|| HdFolder::find(folder).and_then(of)).flatten() })
    }

    /// So many pixels for one of the game.
    fn k(&self) -> u32 {
        if self.fine.is_some() { 2 } else { 1 }
    }

    fn get(&self, n: usize) -> Result<Image, String> {
        let i = self.set.image(n).map_err(|e| format!("picture {n}: {e}"))?;
        let i = Image { w: i.width, h: i.height, rgba: i.rgba };
        let Some(pak) = &self.fine else { return Ok(i) };
        let (w, h) = (2 * i.w, 2 * i.h);
        let there = pak.picture(n as u32).inspect_err(|e| log::info!("picture {n} of the HD patch: {e}")).ok().flatten();
        let Some(mut p) = there.filter(|p| p.width >= w && p.height >= h) else { return Ok(art::twice(&i)) };
        while p.width >= 2 * w && p.height >= 2 * h {
            p = p.half();
        }
        let p = Image { w: p.width, h: p.height, rgba: p.rgba };
        Ok(if (p.w, p.h) == (w, h) { p } else { art::sized(&p, w, h) })
    }

    /// The name of the game. The HD patch has painted one into the page behind it instead and has an
    /// empty picture here: then it is the game's own.
    fn name(&self, german: bool) -> Result<Image, String> {
        let n = if german { 130 } else { 131 };
        let i = self.get(n)?;
        if !is_empty(&i) || self.fine.is_none() {
            return Ok(i);
        }
        let own = self.set.image(n).map_err(|e| format!("picture {n}: {e}"))?;
        Ok(art::twice(&Image { w: own.width, h: own.height, rgba: own.rgba }))
    }

    /// One that is a page of its own.
    fn whole(&self, n: usize) -> Result<Image, String> {
        self.sized(n, (800, 600))
    }

    fn sized(&self, n: usize, (w, h): (u32, u32)) -> Result<Image, String> {
        let k = self.k();
        self.get(n).and_then(|i| if (i.w, i.h) == (w * k, h * k) { Ok(i) } else { Err(format!("picture {n} has another size")) })
    }
}

/// Nothing of it can be seen.
fn is_empty(i: &Image) -> bool {
    i.rgba.chunks_exact(4).all(|p| p[3] <= 8)
}

/// The page of the main menu without a name painted into it ([`Source::name`]): there is moss again.
fn main_page(board: &Image, mut menu: Image, source: &Source) -> Result<Image, String> {
    if source.fine.is_some() && is_empty(&source.get(131)?) {
        let k = source.k();
        art::lay(&mut menu, board, Cut(300, 180, 212, 120).by(k), (522 * k as i32, 26 * k as i32), Fade { left: 8, right: 8, top: 4, bottom: 10 }.by(k));
    }
    Ok(menu)
}

/// All pieces, from the files of the game. `fine`: from those of the HD patch, if it is there.
pub fn pictures(folder: &Path, german: bool, fine: bool) -> Result<Vec<(String, Image)>, String> {
    let from = Source::open(folder, fine)?;
    let (get, whole, k) = (|n: usize| from.get(n), |n: usize| from.whole(n), from.k());
    let mut p = Pieces::new(k > 1);
    let board = whole(42)?;
    let menu = main_page(&board, whole(44)?, &from)?;

    let plain = plain(&board, &menu, &from)?;
    let part = |i: &Image, c: Cut| art::crop(i, c.by(k));
    let faded = |i: Image, f: Fade| art::faded(i, f.by(k));
    let left = part(&plain, Cut(0, 0, LEFT + JOINT, 600));
    let mut tile = part(&plain, Cut(LEFT as i32, 0, TILE, 600));
    // its end goes on in its beginning
    art::lay(&mut tile, &plain, Cut((LEFT + TILE) as i32, 0, JOINT, 600).by(k), (0, 0), Fade { right: JOINT, ..Fade::NONE }.by(k));
    let right = part(&plain, Cut((800 - RIGHT) as i32, 0, RIGHT, 600));
    let ends = |p: &mut Pieces, name: &str, left: Image, right: Image| {
        p.add(&format!("iv.{name}left"), faded(left, Fade { right: JOINT, ..Fade::NONE }));
        p.add(&format!("iv.{name}right"), faded(right, Fade { left: 60, ..Fade::NONE }));
    };
    // (twice as wide as the frame repeats itself: more than there is between the ends on most screens)
    let calm = moss::field(&part(&plain, MOSS), 2 * TILE, k);
    p.add("iv.calm-ground", moss::calmed(moss::twice(&tile), Part::Middle, LEFT as f32, &calm, k));
    ends(&mut p, "calm-", moss::calmed(left.clone(), Part::Left, 0.0, &calm, k), moss::calmed(right.clone(), Part::Right, (800 - RIGHT) as f32, &calm, k));
    p.add("iv.ground", tile);
    ends(&mut p, "", left, right);
    p.add("iv.rocks", whole(49)?);

    // the cartouche and the plate, with a little of the moss around them
    let mut title = part(&board, Cut(200, 0, 406, 106));
    art::lay(&mut title, &get(183)?, Cut(200, 0, 48, 53).by(k), (0, 0), Fade::NONE);
    art::put(&mut title, &get(184)?, (354 * k as i32, 4 * k as i32));
    p.add_in_three("iv.title", &faded(moss::title(title, k), Fade { top: 0, ..Fade::all(8) }), TITLE);
    let mut plate = part(&board, Cut(492, 490, 246, 110));
    decorate(&mut plate, (492, 490), &from)?;
    p.add_in_three("iv.plate", &faded(moss::plate(plate, k), Fade { bottom: 0, ..Fade::all(8) }), PLATE_ENDS);
    for (name, n) in [("iv.back", 65), ("iv.go", 67)] {
        let stone = get(n)?;
        p.add(&format!("{name}-lit"), art::lit(&stone, 1.4));
        p.add(&format!("{name}-off"), art::grey(&stone));
        p.add(name, stone);
    }
    // who is ready: a green stone or a red one, large on the plate and small in a row
    for (name, large, small) in [("ready", 72, 69), ("unready", 71, 85)] {
        let of = |n: usize| get(n).map(|i| art::marked(&art::trimmed(&i), name == "ready"));
        let field = of(large)?;
        p.add(&format!("iv.{name}-lit"), art::lit(&field, 1.3));
        p.add(&format!("iv.{name}"), field);
        p.add(&format!("iv.sign.{name}"), art::squared(&of(small)?));
    }

    for (name, n, cut) in FIGURES {
        // (the heroes stand on the page that has the game's moss, the others on that with the calm one)
        let one = match n == FIGURES[0].1 {
            true => part(&menu, cut),
            false => moss::figure(part(&without_title(whole(n)?, k), cut), &part(&board, cut), k),
        };
        p.add(name, faded(one, Fade::all(12)));
    }
    p.add("iv.logo", from.name(german)?);
    // whose program it is: our own lettering, painted for the look of oak
    let (w, h, rgba) = wusel_ui::files::decode(include_bytes!("../../wusel-skin-oak/assets/name.webp"))?;
    p.add_large("iv.wusel", art::sized(&Image { w, h, rgba }, NAME.0, NAME.1));
    if k > 1 {
        // (whose pictures these are)
        let (w, h, rgba) = wusel_ui::files::decode(include_bytes!("../assets/hd-patch.webp"))?;
        p.add_large("iv.hd", Image { w, h, rgba });
    }
    let (w, h, rgba) = wusel_ui::files::decode(include_bytes!("../assets/icon.webp"))?;
    p.add_large("iv.icon", Image { w, h, rgba });
    p.add_large(GLOW, glow(240, 64));
    p.add_large(GLINT, glow(96, 96));
    // green: friends see them; yellow: they need not expect an answer; without colour: they see nobody
    let stone = art::squared(&art::trimmed(&get(SEEN)?));
    for (name, i) in [("online", stone.clone()), ("away", yellow(&stone)), ("invisible", art::grey(&stone))] {
        p.add(&format!("iv.seen.{name}-lit"), art::lit(&i, 1.4));
        p.add(&format!("iv.seen.{name}"), i);
    }

    // the page of the maps: what kinds there are (the fourth is ours: the game's globe and arrow, and a map), the sunken fields, and the frame around the land
    let (w, h, rgba) = wusel_ui::files::decode(include_bytes!("../assets/to-map.webp"))?;
    let web = web(&get(21)?, &get(322)?, &art::sized(&Image { w, h, rgba }, 60 * k, 40 * k), k);
    for (name, i, on) in [("single", get(59)?, get(60)?), ("several", get(61)?, get(62)?), ("random", get(322)?, get(321)?), ("web", web.clone(), web)] {
        p.add(&format!("iv.kind.{name}-lit"), art::lit(&i, 1.35));
        p.add(&format!("iv.kind.{name}-on"), on);
        p.add(&format!("iv.kind.{name}"), i);
    }
    // whose a map is: the head of the game's settler, a scroll, the sign of this program, and the globe
    let globe = art::squared(&art::trimmed(&part(&web_globe(&get(21)?, k), Cut(0, 0, 25, 40))));
    let scroll = Source::of(folder, 18, fine).and_then(|s| Ok(art::crop(&s.get(15)?, Cut(13, 0, 32, 28).by(s.k())))).unwrap_or_else(|_| art::empty(1, 1));
    let head = part(&get(61)?, Cut(0, 0, 15, 15));
    let (w, h, rgba) = wusel_ui::files::decode(include_bytes!("../assets/icon.webp"))?;
    for (n, i) in [head, art::squared(&scroll), art::sized(&Image { w, h, rgba }, 64, 64), globe].into_iter().enumerate() {
        p.add(&format!("iv.whose.{}-lit", n + 1), art::lit(&i, 1.3));
        p.add(&format!("iv.whose.{}", n + 1), i);
    }
    p.add_large("iv.sunk", sunk());
    p.add_large("iv.slant", slant());
    p.add_large(COVERED, covered(&Source::of(folder, 18, fine).and_then(|s| s.get(25)).or_else(|_| get(332))?));
    let (w, h, rgba) = wusel_ui::files::decode(include_bytes!("../assets/dice.webp"))?;
    let dice = Image { w, h, rgba };
    p.add_large("iv.dice-lit", art::lit(&dice, 1.25));
    p.add_large("iv.dice", dice);
    for (name, s) in KEY_SIGNS {
        let i = key_sign(s);
        p.add_large(&format!("{name}-lit"), art::lit(&i, 1.2));
        p.add_large(name, i);
    }
    p.add_large("iv.dot", dot(false));
    p.add_large("iv.dot-on", dot(true));
    p.add_large("iv.folder", folder_sign());
    // what the campaigns belong to, and each of them: the game's own people and things
    for (name, set, n) in CAMPAIGNS {
        if let Ok(i) = Source::of(folder, set, fine).and_then(|s| s.get(n)) {
            p.add(&format!("iv.camp.{name}"), art::trimmed(&i));
        }
    }
    if let Ok(world) = Source::of(folder, 40, fine).and_then(|s| Ok(art::sized(&s.get(76)?, 800 * k, 600 * k))) {
        for (name, cut) in [("pack-4", Cut(54, 0, 180, 110)), ("pack-5", Cut(490, 84, 180, 110))] {
            p.add(&format!("iv.camp.{name}"), art::crop(&world, cut.by(k)));
        }
    }
    for (name, n) in [("easy", 210), ("normal", 212)] {
        p.add(&format!("iv.level.{name}"), get(n)?);
    }

    // each button: as it is, under the pointer, pressed. The game has them in one size, so low that
    // nothing of what is inside could be repeated: there is moss enough on the board.
    let moss = part(&plain, MOSS);
    let large = |p: &mut Pieces, name: &str, first: usize, edges: (u32, u32, u32, u32), times: (u32, u32), at: (u32, u32)| -> Result<(), String> {
        let edges = (edges.0 * k, edges.1 * k, edges.2 * k, edges.3 * k);
        let of = |n: usize| Ok::<_, String>(art::grown(&get(n)?, edges, times, &moss, (at.0 * k, at.1 * k), Fade { left: 3, top: 3, right: 1, bottom: 1 }.by(k)));
        buttons(p, name, of(first)?, of(first + 1)?);
        Ok(())
    };
    for (n, first) in [194, 196, 198, 200].into_iter().enumerate() {
        large(&mut p, &format!("iv.button.{}", n + 1), first, (9, 9, 9, 11), (3, 7), (50 * n as u32, 90 * n as u32))?;
    }
    for (n, first) in [151, 155, 159, 163].into_iter().enumerate() {
        large(&mut p, &format!("iv.bar.{}", n + 1), first, (9, 8, 9, 9), (3, 5), (30, 95 * n as u32))?;
    }
    large(&mut p, "iv.slab", 149, (8, 8, 9, 9), (3, 7), (70, 40))?;
    // (the brown plate in red: for what is only being tried out)
    let red = |n: usize| Ok::<_, String>(reddened(&art::grown(&get(n)?, (9 * k, 8 * k, 9 * k, 9 * k), (3, 5), &moss, (30 * k, 0), Fade { left: 3, top: 3, right: 1, bottom: 1 }.by(k))));
    buttons(&mut p, "iv.trial", red(151)?, red(152)?);
    let (key, down) = (get(128)?, get(129)?);
    buttons(&mut p, "iv.key", key, down);

    p.add("iv.dark", dark(&whole(43)?, k));
    p.add("iv.sheet", sheet(&plain, k));
    p.add("iv.ring", ring(&get(211)?, k));
    p.add("iv.check", art::beside(&[&get(233)?, &get(234)?]));
    p.add("iv.knob", get(85)?);
    let signs = [
        ("check", 147),
        ("cross", 148),
        ("lock", 87),
        ("right", 107),
        ("left", 109),
        ("up", 111),
        ("down", 113),
        ("star", 253),
        ("computer", 93),
        // (how strong one is: the game's own computers, from yellow to red)
        ("easy", 93),
        ("fair", 95),
        ("hard", 97),
    ];
    for (name, n) in signs {
        p.add(&format!("iv.sign.{name}"), get(n)?);
    }
    p.add("iv.sign.classic", art::grey(&get(93)?));
    p.add("iv.sign.laurel", art::squared(&art::trimmed(&get(146)?)));
    // (whoever has not got the Mission CD has others for some of them)
    let more = Source::of(folder, 18, fine).ok().filter(|s| s.k() == k);
    for (_, name, there, here) in SIGNS {
        let own = there.zip(more.as_ref()).and_then(|(n, s)| s.get(n).ok());
        p.add(name, art::trimmed(&own.map_or_else(|| get(here), Ok)?));
    }
    Ok(p.done())
}

/// The globe of the page "Internet" alone, with its shadow.
fn web_globe(globe: &Image, k: u32) -> Image {
    web(globe, &art::empty(1, 1), &art::empty(1, 1), k)
}

/// Maps from the net: the globe of the page "Internet" behind our sign.
fn web(globe: &Image, random: &Image, land: &Image, k: u32) -> Image {
    let mut out = art::empty(60 * k, 40 * k);
    let (r, mid) = (11.5 * k as f32, (17.0 * k as f32, 13.0 * k as f32));
    let mut round = globe.clone();
    for (n, p) in round.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((n as u32 % globe.w) as f32 + 0.5 - mid.0, (n as u32 / globe.w) as f32 + 0.5 - mid.1);
        p[3] = (f32::from(p[3]) * (r - x.hypot(y) + 0.5).clamp(0.0, 1.0)) as u8;
    }
    let from = Cut(5, 1, 24, 24).by(k);
    let mut shade = round.clone();
    shade.rgba.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[0, 0, 0, p[3] / 5 * 3]));
    art::lay(&mut out, &shade, from, (2 * k as i32, 7 * k as i32), Fade::NONE);
    art::lay(&mut out, &round, from, (0, 6 * k as i32), Fade::NONE);
    art::put(&mut out, land, (0, 0));
    // (the arrow between somebody and the question mark)
    art::lay(&mut out, random, Cut(25, 10, 15, 18).by(k), (25 * k as i32, 10 * k as i32), Fade::NONE);
    out
}

/// The colours of an edge that is cut into the board: in the shade at the left and above, in the light on the other sides.
const SHADE: [u8; 4] = [18, 23, 10, 255];
const LIGHT: [u8; 4] = [196, 194, 132, 190];
/// What a match on a random map is called.
const GOLD: [u8; 4] = [255, 225, 74, 255];
/// So much further from a well than its stones stand the things that are wider than these.
const AWAY: f32 = 3.5;
/// What stands beside the key of a map.
const KEY_SIGNS: [(&str, Sign); 3] = [("iv.copy", Sign::Copy), ("iv.paste", Sign::Paste), ("iv.done", Sign::Check)];

/// A field that lies a little deeper than the board, 8 pixels of edge.
fn sunk() -> Image {
    let (side, edge) = (64_i32, 6_i32);
    let mut i = art::empty(side as u32, side as u32);
    for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = (n as i32 % side, n as i32 / side);
        let (dark, light) = (x.min(y), (side - 1 - x).min(side - 1 - y));
        let near = dark.min(light);
        let c = match () {
            _ if near < edge && dark <= light => SHADE,
            _ if near < edge => LIGHT,
            // the shadow of the upper edge
            _ if dark < edge + 6 => [10, 15, 4, (150 - 18 * (dark - edge)) as u8],
            _ => [10, 16, 4, 42],
        };
        p.copy_from_slice(&c);
    }
    i
}

/// Golden light that ends nowhere: behind a word that nobody has read yet, and a spark that goes over it.
const GLOW: &str = "iv.glow";
const GLINT: &str = "iv.glint";

fn glow(w: u32, h: u32) -> Image {
    let mut i = art::empty(w, h);
    for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((n as u32 % w) as f32 + 0.5, (n as u32 / w) as f32 + 0.5);
        let far = (2.0 * x / w as f32 - 1.0).hypot(2.0 * y / h as f32 - 1.0).min(1.0);
        p.copy_from_slice(&[255, 206, 84, (255.0 * (1.0 - far).powi(2) * (1.0 + 2.0 * far)) as u8]);
    }
    i
}

/// The light behind what is new swells and fades, and now and then a spark goes from its left to its right. `calm`: it only
/// shines. The answer: when to come again.
pub fn alive(list: &mut List, now: f64, calm: bool) -> f64 {
    const BREATH: f64 = 2.4;
    const SPARK: f64 = 4.8;
    let glow = id(GLOW);
    let Some(n) = list.cmds.iter().position(|c| matches!(c, Cmd::Picture { pic, .. } if *pic == glow)) else { return f64::INFINITY };
    let Cmd::Picture { pic, at, part, tint, .. } = list.cmds[n] else { return f64::INFINITY };
    let of = |seen: f32| [tint[0], tint[1], tint[2], (f32::from(tint[3]) * seen) as u8];
    let swell = if calm { 0.6 } else { 0.5 - 0.5 * (now / BREATH * std::f64::consts::TAU).cos() as f32 };
    list.cmds[n] = Cmd::Sprite { pic, at, part, tint: of(0.25 + 0.5 * swell), light: true, behind: None };
    if calm {
        return f64::INFINITY;
    }
    // (a second on its way, brightest in the middle)
    let t = (now % SPARK) as f32;
    if t < 1.0 {
        let side = at.h * 1.1;
        let spark = Rect::new(at.x + (at.w - side) * t, at.y + (at.h - side) / 2.0, side, side);
        let sprite = Cmd::Sprite { pic: id(GLINT), at: spark, part, tint: of((t * std::f32::consts::PI).sin()), light: true, behind: None };
        list.cmds.insert(n + 1, sprite);
    }
    1.0 / 30.0
}

/// How much wider than high the land of a map is on its picture.
const LAND: f32 = 1.732;

/// The same edge around the land of a map, which is slanted by a third of its width.
fn slant() -> Image {
    let (w, h, thick) = (1080.0_f32, (1080.0 / LAND).round(), 12.0_f32);
    let mut i = art::empty(w as u32, h as u32);
    // how far inside of the slanted sides a point is
    let (dx, dy) = (w / 3.0, h);
    let long = dx.hypot(dy);
    for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((n % w as usize) as f32 + 0.5, (n / w as usize) as f32 + 0.5);
        let at = dx * (1.0 - y / h);
        let (left, right) = ((x - at) * dy / long, (at + w - dx - x) * dy / long);
        let (dark, light) = (left.min(y), right.min(h - y));
        let near = dark.min(light);
        let seen = (near + 0.5).clamp(0.0, 1.0) * (thick - near + 0.5).clamp(0.0, 1.0);
        let c = if dark <= light { SHADE } else { [LIGHT[0], LIGHT[1], LIGHT[2], 255] };
        p.copy_from_slice(&[c[0], c[1], c[2], (255.0 * seen) as u8]);
    }
    i
}

/// Whom the pages of the campaigns show, as in the game: the campaign or the pack, the set, the picture.
const CAMPAIGNS: [(&str, u32, usize); 18] = [
    ("pack-1", 0, 73),
    ("pack-2", 28, 141),
    ("pack-3", 18, 19),
    ("roman", 18, 17),
    ("viking", 18, 13),
    ("maya", 18, 21),
    ("dark", 0, 75),
    ("trojan", 28, 141),
    ("ao_roman", 28, 131),
    ("ao_viking", 28, 101),
    ("ao_maya", 28, 8),
    ("ao_settle", 28, 6),
    ("md_dark", 18, 17),
    ("md_conquer", 18, 13),
    ("md_historical", 18, 21),
    ("md_eco", 18, 19),
    ("md_conflict", 0, 250),
    ("md_bonus", 18, 11),
];

/// Who tells of a campaign, on the left of the page with its missions: the campaign, the set, the page, how far they reach.
const TELLERS: [(&str, u32, usize, u32); 12] = [
    ("roman", 0, 39, 214),
    ("viking", 18, 61, 300),
    ("maya", 18, 58, 290),
    ("dark", 0, 41, 474),
    ("trojan", 28, 139, 440),
    ("ao_roman", 28, 134, 440),
    ("ao_viking", 28, 137, 450),
    ("ao_maya", 28, 133, 410),
    ("ao_settle", 28, 132, 446),
    ("md_dark", 18, 59, 262),
    ("md_conquer", 18, 61, 300),
    ("md_historical", 18, 58, 290),
];
/// The part of the page they stand on, but for how wide it is.
const TELLER: (i32, i32, u32) = (36, 122, 426);

/// The hole for a red stone beside one of a few choices, and the same with the stone.
fn dot(on: bool) -> Image {
    let side = 72_u32;
    let mut i = art::empty(side, side);
    let mid = side as f32 / 2.0;
    for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((n as u32 % side) as f32 + 0.5 - mid, (n as u32 / side) as f32 + 0.5 - mid);
        let r = x.hypot(y);
        // (golden rim, lit from above; inside it is dark, and darker at the top)
        let gold = 0.72 - 0.4 * y / mid;
        let seen = (mid - 1.0 - r).clamp(0.0, 1.0);
        let c = match () {
            _ if r > mid - 9.0 => [205.0 * gold + 40.0, 165.0 * gold + 28.0, 82.0 * gold + 12.0],
            _ if r > mid - 12.0 => [28.0, 16.0, 6.0],
            _ if on && r < mid - 16.0 => {
                let shine = (1.0 - (x + 6.0).hypot(y + 8.0) / 22.0).clamp(0.0, 1.0);
                [96.0 + 158.0 * shine, 14.0 + 170.0 * shine * shine, 46.0 + 170.0 * shine]
            }
            _ => [34.0 + 34.0 * (y / mid + 1.0) / 2.0, 20.0 + 22.0 * (y / mid + 1.0) / 2.0, 11.0 + 12.0 * (y / mid + 1.0) / 2.0],
        };
        p.copy_from_slice(&[c[0].min(255.0) as u8, c[1].min(255.0) as u8, c[2].min(255.0) as u8, (255.0 * seen) as u8]);
    }
    i
}

/// What takes the key of a map along (two sheets), what brings one here (a sheet on a board, with a red arrow into it), and
/// that it is done: painted like the things of the game, with light from the upper left.
fn key_sign(of: Sign) -> Image {
    const SIDE: u32 = 120;
    type Point = (f32, f32);
    // how far inside of a box around `at` with round corners, which leans a little
    fn sheet((x, y): Point, at: Point, half: Point, lean: f32, c: f32) -> f32 {
        let ((sin, cos), (x, y)) = (lean.sin_cos(), (x - at.0, y - at.1));
        let (dx, dy) = ((x * cos + y * sin).abs() - half.0 + c, (y * cos - x * sin).abs() - half.1 + c);
        c - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
    }
    // how far inside of a line from `a` to `b`
    fn stroke((x, y): Point, a: Point, b: Point, half: f32) -> f32 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        half - (x - a.0 - t * dx).hypot(y - a.1 - t * dy)
    }
    const PAPER: [f32; 3] = [246.0, 222.0, 164.0];
    const INK: [f32; 3] = [140.0, 92.0, 46.0];
    const WOOD: [f32; 3] = [150.0, 88.0, 40.0];
    const GOLD: [f32; 3] = [236.0, 186.0, 78.0];
    const RUBY: [f32; 3] = [214.0, 34.0, 92.0];
    // one thing over the others: a dark line around it, a light edge above and a dark one below
    let mut i = art::empty(SIDE, SIDE);
    let mut lay = |c: [f32; 3], rim: f32, inside: &dyn Fn(Point) -> f32| {
        for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
            let at = ((n as u32 % SIDE) as f32 + 0.5, (n as u32 / SIDE) as f32 + 0.5);
            let d = inside(at);
            if d <= -1.0 - rim {
                continue;
            }
            // (which way the edge looks: to the light, or away from it)
            let faces = inside((at.0 + 1.5, at.1 + 1.5)) - inside((at.0 - 1.5, at.1 - 1.5));
            let edge = (1.0 - (d - 1.0) / 7.0).clamp(0.0, 1.0) * (faces / 4.0).clamp(-1.0, 1.0);
            let shade = 1.1 - 0.32 * (at.0 + at.1) / (2.0 * SIDE as f32) + if edge > 0.0 { 0.34 * edge } else { 0.5 * edge };
            let own = d.clamp(0.0, 1.0);
            let color = c.map(|c| (c * if rim > 0.0 { shade } else { 1.0 }).min(255.0) * own);
            let over = (d + rim).clamp(0.0, 1.0);
            let was = f32::from(p[3]) / 255.0;
            let all = over + was * (1.0 - over);
            if all <= 0.0 {
                continue;
            }
            let dark = [34.0, 18.0, 6.0].map(|c: f32| c * (1.0 - own));
            for k in 0..3 {
                p[k] = (((color[k] + dark[k]) * over + f32::from(p[k]) * was * (1.0 - over)) / all) as u8;
            }
            p[3] = (all * 255.0) as u8;
        }
    };
    match of {
        Sign::Copy => {
            for (at, lean) in [((46.0, 48.0), -0.14), ((72.0, 68.0), 0.07)] {
                lay(PAPER, 5.0, &|p| sheet(p, at, (31.0, 39.0), lean, 5.0));
                for (n, long) in [17.0, 19.0, 11.0].into_iter().enumerate() {
                    let y = at.1 - 17.0 + 16.0 * n as f32;
                    lay(INK, 0.0, &|p| stroke(p, (at.0 - 18.0, y - 18.0 * lean), (at.0 - 18.0 + 2.0 * long, y + (2.0 * long - 18.0) * lean), 3.2));
                }
            }
        }
        Sign::Paste => {
            lay(WOOD, 5.0, &|p| sheet(p, (60.0, 63.0), (42.0, 48.0), 0.0, 9.0));
            lay(PAPER, 2.0, &|p| sheet(p, (60.0, 67.0), (32.0, 38.0), 0.0, 3.0));
            lay(GOLD, 4.0, &|p| sheet(p, (60.0, 18.0), (21.0, 10.0), 0.0, 6.0));
            let head = |p: Point| {
                // (a triangle that points down)
                let (x, y) = ((p.0 - 60.0).abs(), p.1);
                (y - 64.0).min((94.0 - y - x * 1.2) / 1.56)
            };
            lay(RUBY, 4.0, &|p| head(p).max(sheet(p, (60.0, 54.0), (9.0, 16.0), 0.0, 2.0)));
        }
        _ => lay(GOLD, 5.0, &|p| stroke(p, (24.0, 62.0), (48.0, 88.0), 10.0).max(stroke(p, (48.0, 88.0), (96.0, 30.0), 10.0))),
    }
    i
}

/// A folder, for the maps something was saved of: painted like the things of the game, with light from the upper left.
fn folder_sign() -> Image {
    let (w, h) = (136_u32, 112_u32);
    let mut i = art::empty(w, h);
    let round = |x: f32, y: f32, (l, t, r, b): (f32, f32, f32, f32), c: f32| {
        // how far inside of a box with round corners
        let (dx, dy) = ((l + c - x).max(x - r + c).max(0.0), (t + c - y).max(y - b + c).max(0.0));
        if dx > 0.0 && dy > 0.0 { c - dx.hypot(dy) } else { (x - l).min(r - x).min(y - t).min(b - y) }
    };
    for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((n as u32 % w) as f32 + 0.5, (n as u32 / w) as f32 + 0.5);
        let back = round(x, y, (8.0, 10.0, 56.0, 60.0), 9.0).max(round(x, y, (8.0, 24.0, 124.0, 100.0), 10.0));
        let front = round(x, y, (8.0, 40.0, 128.0, 104.0), 10.0);
        let (inside, base) = if front > 0.0 { (front, 1.0) } else { (back, 0.72) };
        if inside <= 0.0 {
            continue;
        }
        let fall = 1.12 - 0.5 * y / h as f32;
        let edge = if inside < 5.0 { if x + y < 110.0 { 1.35 } else { 0.55 } } else { 1.0 };
        let c = [226.0, 178.0, 92.0].map(|c: f32| (c * base * fall * edge).min(255.0) as u8);
        p.copy_from_slice(&[c[0], c[1], c[2], (255.0 * inside.min(1.0)) as u8]);
    }
    i
}

/// A land nobody knows yet: dark, with the game's question mark on it.
const COVERED: &str = "iv.covered";

fn covered(mark: &Image) -> Image {
    let (w, h) = (540.0_f32, (540.0 / LAND).round());
    let mut i = art::empty(w as u32, h as u32);
    for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((n % w as usize) as f32 + 0.5, (n / w as usize) as f32 + 0.5);
        let from = w / 3.0 * (1.0 - y / h);
        let inside = (x - from).min(from + w * 2.0 / 3.0 - x);
        // (a little lighter in the middle)
        let light = 1.0 - ((x - w / 2.0) / w).hypot((y - h / 2.0) / h);
        let c = [30.0, 42.0, 24.0].map(|c: f32| (c * (0.45 + 0.75 * light)) as u8);
        p.copy_from_slice(&[c[0], c[1], c[2], (255.0 * (inside + 0.5).clamp(0.0, 1.0)) as u8]);
    }
    let mark = art::trimmed(mark);
    let high = (h * 0.5) as u32;
    let mark = art::sized(&mark, mark.w * high / mark.h.max(1), high);
    let at = ((i.w - mark.w) as i32 / 2, (i.h - mark.h) as i32 / 2);
    art::put(&mut i, &mark, at);
    i
}

/// A green stone in yellow: as much as it is greener than anything else it gets red as well.
fn yellow(i: &Image) -> Image {
    let mut out = i.clone();
    for p in out.rgba.chunks_exact_mut(4) {
        let more = f32::from(p[1].saturating_sub(p[0].max(p[2])));
        p[0] = (f32::from(p[0]) + 1.45 * more).min(255.0) as u8;
        p[1] = (f32::from(p[1]) + 0.2 * more).min(255.0) as u8;
    }
    out
}

/// Brown wood in red.
fn reddened(i: &Image) -> Image {
    let mut out = i.clone();
    for p in out.rgba.chunks_exact_mut(4) {
        for (c, by) in p.iter_mut().zip([1.22, 0.72, 0.6]) {
            *c = (f32::from(*c) * by).min(255.0) as u8;
        }
    }
    out
}

/// Its name.
pub fn logo(folder: &Path, german: bool, fine: bool) -> Result<Image, String> {
    let from = Source::open(folder, fine)?;
    let name = art::trimmed(&from.name(german)?);
    // (its letters are so small that steps would be seen even twice as large)
    Ok(if from.k() > 1 { name } else { art::soft(&art::twice(&art::twice(&name)), 2.2, 1.1, 2.4) })
}

/// The same as it is in the files of the game, never that of the HD patch, for [`crate::names`].
pub fn raw_name(folder: &Path, german: bool) -> Result<Image, String> {
    Source::open(folder, false)?.name(german)
}

/// Where the game has painted what its campaigns are about: the campaign, the set, the page in it
/// and the part of that page.
const PAINTED: [(&str, u32, usize, Cut); 24] = [
    ("tutorial", 0, 47, Cut(10, 20, 600, 300)),
    ("roman", 0, 254, Cut(60, 90, 500, 265)),
    ("viking", 0, 256, Cut(60, 60, 540, 290)),
    ("maya", 0, 255, Cut(40, 60, 550, 290)),
    ("dark", 0, DARK, Cut(30, 100, 600, 310)),
    ("trojan", 28, WAITS, Cut(40, 50, 560, 290)),
    ("ao_roman", 18, 59, Cut(60, 130, 420, 230)),
    ("ao_viking", 18, 61, Cut(70, 120, 620, 340)),
    ("ao_maya", 18, 58, Cut(60, 130, 600, 320)),
    ("ao_settle", 18, 57, Cut(80, 110, 640, 340)),
    ("md_dark", 18, 59, Cut(80, 130, 640, 340)),
    ("md_historical", 0, 255, Cut(320, 80, 280, 155)),
    ("md_conquer", 0, 256, Cut(360, 105, 240, 135)),
    ("md_eco", 18, 57, Cut(60, 190, 420, 230)),
    ("md_conflict", 18, 57, Cut(320, 110, 420, 230)),
    ("md_bonus", 0, 254, Cut(250, 190, 330, 180)),
    ("md2_roman", 0, 254, Cut(80, 185, 330, 180)),
    ("md2_viking", 0, 256, Cut(110, 65, 340, 190)),
    ("md2_trojan", 28, WAITS, Cut(60, 50, 420, 230)),
    ("md2_maya", 0, 255, Cut(30, 150, 330, 180)),
    ("xmd3_roman", 18, 59, Cut(60, 120, 500, 270)),
    ("xmd3_viking", 18, 61, Cut(60, 200, 420, 230)),
    ("xmd3_trojan", 28, WAITS, Cut(40, 60, 640, 340)),
    ("xmd3_maya", 18, 58, Cut(60, 130, 420, 230)),
];

/// The page with the one who serves the darkness …
const DARK: usize = 41;
/// … and that with a bar for whoever waits, of which only the figure is wanted.
const WAITS: usize = 96;

/// The paintings of the campaigns, for whoever wants several of them: the files stay open.
pub struct Paintings {
    folder: PathBuf,
    pub fine: bool,
    sets: Vec<(u32, Source)>,
    /// The board with nothing on it.
    plain: Option<Image>,
}

impl Paintings {
    pub fn new(folder: &Path, fine: bool) -> Paintings {
        Paintings { folder: folder.into(), fine, sets: Vec::new(), plain: None }
    }

    /// `campaign`: such as `s4:roman`. An error where a file of an add-on is missing.
    pub fn get(&mut self, campaign: &str) -> Result<Image, String> {
        if let Some(of) = campaign.strip_prefix("page:") {
            return self.teller(of).or_else(|_| self.get(of));
        }
        let name = campaign.strip_prefix("s4:").unwrap_or(campaign);
        let (_, set, n, cut) = *PAINTED.iter().find(|p| p.0 == name).ok_or("nothing is painted of that")?;
        // a painting has a frame of its own, the figures stand before the moss of the board
        let painting = set == 0 && (254..=256).contains(&n);
        let (page, k) = {
            let s = self.set(set)?;
            (if painting { s.sized(n, (618, 442))? } else { s.whole(n)? }, s.k())
        };
        let page = if painting { page } else { self.on_moss(page, k, n)? };
        let mut i = art::crop(&page, cut.by(k));
        if n == DARK {
            for p in i.rgba.chunks_exact_mut(4) {
                for (c, night) in p.iter_mut().zip([44u16, 16, 78]) {
                    *c = ((u16::from(*c) * 58 + night * 42) / 100) as u8;
                }
            }
        }
        Ok(if k > 1 { i } else { art::twice(&i) })
    }

    /// Whoever tells of a campaign, without the board they stand on.
    fn teller(&mut self, campaign: &str) -> Result<Image, String> {
        let name = campaign.strip_prefix("s4:").unwrap_or(campaign);
        let (_, set, n, right) = *TELLERS.iter().find(|p| p.0 == name).ok_or("nobody tells of that")?;
        let (page, k) = {
            let s = self.set(set)?;
            (s.whole(n)?, s.k())
        };
        let page = self.on_moss(page, k, n)?;
        let empty = self.plain.clone().ok_or("no board")?;
        let cut = Cut(TELLER.0, TELLER.1, right - TELLER.0 as u32, TELLER.2).by(k);
        let i = art::faded(moss::figure(art::crop(&page, cut), &art::crop(&empty, cut), k), Fade::all(12).by(k));
        Ok(if k > 1 { i } else { art::twice(&i) })
    }

    fn set(&mut self, number: u32) -> Result<&Source, String> {
        let at = match self.sets.iter().position(|s| s.0 == number) {
            Some(at) => at,
            None => {
                self.sets.push((number, Source::of(&self.folder, number, self.fine)?));
                self.sets.len() - 1
            }
        };
        Ok(&self.sets[at].1)
    }

    /// The figures of a page without its cartouche and without what else is on it.
    fn on_moss(&mut self, mut page: Image, k: u32, n: usize) -> Result<Image, String> {
        if self.plain.is_none() {
            let s = self.set(0)?;
            let made = plain(&s.whole(42)?, &s.whole(44)?, s)?;
            self.plain = Some(made);
        }
        let Some(plain) = self.plain.as_ref().filter(|p| p.w == page.w) else { return Err("only some of the files are finer".into()) };
        if n == WAITS {
            art::lay(&mut page, plain, Cut(420, 225, 270, 150).by(k), (420 * k as i32, 225 * k as i32), Fade::all(8).by(k));
        }
        let page = without_title(page, k);
        let mut all = plain.clone();
        art::put(&mut all, &page, (0, 0));
        Ok(all)
    }
}

/// Leaves, mushrooms and jewels fill what the background leaves out. `at`: where `to` was cut out.
fn decorate(to: &mut Image, at: (i32, i32), from: &Source) -> Result<(), String> {
    let k = from.k() as i32;
    for (n, x, y) in [(190, 10, 19), (185, 769, 18), (186, 711, 212), (187, 607, 0), (188, 0, 524), (189, 0, 470), (193, 711, 579)] {
        art::put(to, &from.get(n)?, ((x - at.0) * k, (y - at.1) * k));
    }
    Ok(())
}

/// The board with nothing on it: where the cartouche and the plate are, the main menu has none.
fn plain(board: &Image, menu: &Image, source: &Source) -> Result<Image, String> {
    let (mut p, k) = (board.clone(), source.k());
    let mut lay = |from: &Image, c: Cut, at: (i32, i32), f: Fade| art::lay(&mut p, from, c.by(k), (at.0 * k as i32, at.1 * k as i32), f.by(k));
    lay(menu, Cut(200, 0, 406, 94), (200, 0), Fade { top: 0, ..Fade::all(8) });
    // … but the feathers and the horns of its heroes: the same moss stands beside them
    lay(menu, Cut(524, 22, 48, 80), (200, 22), Fade::all(8));
    lay(board, Cut(150, 116, 300, 40), (366, 70), Fade::all(10));
    lay(board, Cut(150, 112, 300, 34), (200, 84), Fade::all(8));
    lay(board, Cut(150, 112, 206, 34), (404, 84), Fade::all(8));
    lay(menu, Cut(596, 490, 138, 110), (596, 490), Fade { bottom: 0, ..Fade::all(8) });
    lay(menu, Cut(490, 548, 120, 52), (490, 548), Fade { left: 6, right: 6, ..Fade::NONE });
    // (as far as the last of its dark figures reaches: with the HD patch that is a little further)
    lay(board, Cut(490 - TILE as i32, 490, 152, 60), (490, 490), Fade { bottom: 0, ..Fade::all(8) });
    // (below them the dark line is another one)
    lay(board, Cut(300, 545, 152, 13), (490, 545), Fade { top: 3, right: 6, ..Fade::NONE });
    decorate(&mut p, (0, 0), source)?;
    Ok(p)
}

fn buttons(p: &mut Pieces, name: &str, up: Image, down: Image) {
    // the state stands before the number
    let of = |state: &str| match name.rsplit_once('.') {
        Some((a, n)) if n.parse::<u8>().is_ok() => format!("{a}{state}.{n}"),
        _ => format!("{name}{state}"),
    };
    p.add(&of("-lit"), art::lit(&up, 1.4));
    p.add(&of("-down"), down);
    p.add(name, up);
}

/// Beside the heads of the figures begins the cartouche with the title: nothing is left of it.
fn without_title(mut i: Image, k: u32) -> Image {
    for y in 0..106 * k {
        let from = 205 * k + y.saturating_sub(55 * k) * 3 / 4;
        for x in from..i.w {
            // soft at its edge
            let seen = 1.0 - ((x - from + 1) as f32).min((106 * k - y) as f32) / (6 * k) as f32;
            let seen = seen.max(0.0);
            if let Some(a) = i.rgba.get_mut(((y * i.w + x) * 4 + 3) as usize) {
                *a = (f32::from(*a) * seen) as u8;
            }
        }
    }
    i
}

/// The sunken field for lists, its inside as wide as the moss repeats itself.
fn dark(from: &Image, k: u32) -> Image {
    let mut d = art::empty((5 + TILE + 7) * k, 386 * k);
    art::lay(&mut d, from, Cut(308, 97, 5 + TILE, 386).by(k), (0, 0), Fade::NONE);
    art::lay(&mut d, from, Cut(649, 97, 7, 386).by(k), (((5 + TILE) * k) as i32, 0), Fade::NONE);
    d
}

/// A board of its own with the golden edge of the large one.
fn sheet(plain: &Image, k: u32) -> Image {
    let k = k as i32;
    let edge = 20 * k;
    let size = TILE as i32 * k + 2 * edge;
    let mut s = art::empty(size as u32, size as u32);
    let pixel = |x: i32, y: i32| art::crop(plain, Cut(x, y, 1, 1));
    for y in 0..size {
        for x in 0..size {
            let (l, t, r, b) = (x, y, size - 1 - x, size - 1 - y);
            let near = l.min(t).min(r).min(b);
            // along the sides the frame is straight for a hundred pixels: there and back
            let along = |v: i32| {
                let n = v.rem_euclid(180 * k);
                196 * k + if n < 90 * k { n } else { 180 * k - 1 - n }
            };
            let c = match () {
                _ if near >= edge => pixel(LEFT as i32 * k + x - edge, 130 * k + y - edge),
                _ if near == t => pixel(LEFT as i32 * k + x, 19 * k + t),
                _ if near == b => pixel(LEFT as i32 * k + x, 562 * k - 1 - b),
                _ if near == l => pixel(57 * k + l, along(y)),
                _ => pixel(743 * k - 1 - r, along(y)),
            };
            art::put(&mut s, &c, (x, y));
        }
    }
    s
}

/// The four golden corners around what is chosen, without what was between them.
fn ring(from: &Image, k: u32) -> Image {
    let (long, thin) = (14 * k, 5 * k);
    let mut out = art::empty(from.w, from.h);
    let (w, h) = (from.w as i32, from.h as i32);
    let arm = long as i32;
    for (x, y) in [(0, 0), (w - arm, 0), (0, h - arm), (w - arm, h - arm)] {
        // only the two arms, no part of the picture inside
        let (ax, ay) = (if x == 0 { 0 } else { w - thin as i32 }, if y == 0 { 0 } else { h - thin as i32 });
        art::lay(&mut out, from, Cut(x, ay, long, thin), (x, ay), Fade::NONE);
        art::lay(&mut out, from, Cut(ax, y, thin, long), (ax, y), Fade::NONE);
    }
    out
}

/// The board on a screen. `calm`: words stand on it.
fn ground(room: &Room, calm: bool) -> Ground {
    // (the rocks above and below may leave a low one)
    let mut b = Ground::new(room, (9.0, 13.0));
    let (w, h) = (b.w, b.h);
    let (middle, left, right, wide) = match calm {
        true => ("iv.calm-ground", "iv.calm-left", "iv.calm-right", 2 * TILE),
        false => ("iv.ground", "iv.left", "iv.right", TILE),
    };
    b.repeated(middle, (LEFT as f32, w - RIGHT as f32 + 60.0), wide as f32, 0.0, h);
    b.stretched(left, 0.0, 0.0, (LEFT + JOINT) as f32, h);
    b.stretched(right, w - RIGHT as f32, 0.0, RIGHT as f32, h);
    // (black beside it: see [`no_wider`])
    if b.x > 0.5 {
        let side = b.x / b.z + 1.0;
        b.stretched("beside", -side, 0.0, side, h);
        b.stretched("beside", w, 0.0, side, h);
    }
    b
}

/// The part of a screen a page takes: none is wider than 16:9, and beside it there is nothing.
fn no_wider(room: &Room) -> Room {
    let (mut r, wide) = (*room, (room.screen.h * 16.0 / 9.0).round());
    if r.screen.w > wide + 1.0 {
        r.screen.x += (r.screen.w - wide) / 2.0;
        r.screen.w = wide;
    }
    r
}

fn stand(b: &mut Ground, name: &str) {
    if let Some((_, _, c)) = FIGURES.iter().find(|f| f.0 == name) {
        b.piece(name, c.0 as f32, c.1 as f32, c.2 as f32, c.3 as f32);
    }
}

/// `hd`: with the pictures of the HD patch.
pub fn arrange(page: &Page, room: &Room, theme: &Theme, hd: bool) -> Option<Node> {
    let room = &no_wider(room);
    if &*page.kind == "choose" {
        return choices(page, room);
    }
    if &*page.kind == "behind"
        && let Some(Body::Story { pic: Some(p), .. }) = page.part("land")
    {
        return Some(large(&page.title, *p, room));
    }
    if !board::has_a_ground(page) {
        return None;
    }
    let first = &*page.kind == "start";
    let mut b = ground(&board::above_the_help(page, room), !first);
    if first {
        return Some(start(page, room, b, theme, hd));
    }
    let z = b.z;
    // (a page with much on it for somebody near: its frame takes little of it)
    let fine = room.is_fine() && !b.low;
    let small = match () {
        _ if b.low => 0.72,
        _ if fine => 0.6,
        _ => 1.0,
    };
    let (mut left, right) = ((SIDE * z + b.x).max(0.0), (b.x + (b.w - SIDE) * z).min(room.w));
    let from = match () {
        _ if b.low => 74.0,
        _ if fine => 62.0,
        _ => TOP,
    };
    let top = (b.y + z * from).max(0.0);
    let low = (b.y + LOW * z).min(room.h);

    // somebody stands there if the page has room for them
    let table = page.parts.iter().any(|p| p.slot == "people");
    let enough = if board::is_quiet(page) { 900.0 } else { 1252.0 };
    if let Some((name, w)) = figure(&page.kind)
        && !table
        && !(Places::fits(&b, room, 26.0) && b.h <= 640.0)
        && !b.low
        && right - b.x - w * z >= enough
    {
        stand(&mut b, name);
        left = b.x + w * z;
    }

    // what is still being tried out: its button in the upper right corner, on every page that has it
    let tries = wusel_ui::skin::tried_of(page);
    let rest = tries.is_some().then(|| Page { parts: page.parts.iter().filter(|p| p.slot != TRIES).cloned().collect(), ..page.clone() });
    if let Some(n) = tries {
        let name = if let Some(Body::Items(l)) = page.part(TRIES) { l.items.first().map_or("", |i| &*i.name) } else { "" };
        let w = (board::wide(name, Role::Body, theme) * SMALL / z + 62.0).max(150.0);
        b.put(n, b.w - SIDE - w - 6.0, if b.low { 14.0 } else { 26.0 }, w, 28.0);
    }
    let page = rest.as_ref().unwrap_or(page);

    // the title in its cartouche, which is as wide as it takes
    let words = (board::wide(&page.title, Role::Title, theme) / z / small + 20.0).clamp(180.0, (b.w - 300.0) / small);
    let (w, h) = ((226.0 + words) * small, 106.0 * small);
    let (x, y) = ((b.w - w) / 2.0, if b.low { 8.0 } else { 0.0 });
    b.in_three("iv.title", TITLE, x, y, w, h, small);
    let name = column(vec![title(&page.title).lines(1).centered()]).align(Align::Stretch, Align::Center);
    // (a line of letters needs some height on a small screen, too)
    let high = (38.0 * small).max(58.0 / z);
    b.put(name, x + 96.0 * small, y + 57.0 * small - high / 2.0, w - 192.0 * small, high);

    // the stones: back, and on. As in the game nothing but their arrows is on them; what they do is
    // said to whoever points at them.
    let act = board::main_act(page);
    let mut corner = None;
    if page.back.is_some() || act.is_some() {
        let k = if fine { 0.7 } else { 1.0 };
        let (left, top) = (b.w - PLATE.0 + PLATE.2 * (1.0 - k), PLATE.1 + PLATE.3 * (1.0 - k));
        b.in_three("iv.plate", PLATE_ENDS, left, top, PLATE.2 * k, PLATE.3 * k, k);
        corner = Some(((PLATE.2 * k - 14.0) * z, (LOW - top - 4.0) * z));
        // (a finger needs more than the stone)
        let (w, h) = ((room.finger / z).max(47.0 * k), 69.0 * k);
        let mut stone = |of: Id, name: &str, at: f32, does: &dyn Fn(Node) -> Node| {
            let stone = picture(id(name), 43.0 * k * z, 65.0 * k * z).stages(&format!("{name}-lit"), "", &format!("{name}-off"));
            let n = press(of, stack(vec![stone.anchor(0.5, 0.5)]).fill()).look("stone").hint_over();
            b.put(does(n), left + at * k - w / 2.0, top + 58.5 * k - h / 2.0, w, h);
        };
        if let Some(word) = &page.back {
            stone(BACK, "iv.back", 40.0, &|n| n.key(Action::Back).help(word));
        }
        let says = |i: &Item| match i.help.is_empty() {
            true => i.name.to_string(),
            false => format!("{}: {}", i.name, i.help),
        };
        // whoever says whether they are ready has the field in the middle of the plate for it, and
        // the stone beside it is the host's
        let field = |i: &&Item| matches!(i.sign, Some(Sign::Ready | Sign::Unready));
        if let Some(i) = act.filter(|i| !field(i)) {
            stone(i.id, "iv.go", 210.0, &|n| board::acts(i, n).help(&says(i)));
        }
        if let Some(i) = act.filter(field) {
            let name = if i.sign == Some(Sign::Ready) { "iv.ready" } else { "iv.unready" };
            let (w, h) = (82.0 * k, 34.0 * k);
            let oval = picture(id(name), w * z, h * z).stages(&format!("{name}-lit"), "", "");
            let n = press(i.id, stack(vec![oval.anchor(0.5, 0.5)]).fill()).look("stone").hint_over();
            let high = (room.finger / z).max(h);
            b.put(board::acts(i, n).help(&says(i)), left + 125.5 * k - w / 2.0, top + 61.0 * k - high / 2.0, w, high);
            b.piece("iv.go-off", left + (210.0 - 21.5) * k, top + (58.5 - 32.5) * k, 43.0 * k, 65.0 * k);
        }
    }

    let own = match &*page.kind {
        "maps" | "library" => maps(page, room, &mut b, theme),
        "map-key" | "generator" => chance(page, room, &mut b, theme),
        "free" => lobby(page, room, &mut b, theme),
        "campaigns" => campaigns(page, room, &mut b, theme),
        "campaign" => missions(page, room, &mut b, theme),
        "saves" | "replays" if page.part("tabs").is_some() => saved(page, room, &mut b, theme),
        "online" if page.part("host").is_some() => meeting(page, room, &mut b, theme),
        "extras" => support(page, room, &mut b, theme),
        "first-day" if page.id == id("account") => account(page, room, &mut b, theme) || listed(page, room, &mut b, theme),
        "briefing" => briefing(page, room, &mut b, theme),
        "profile" => profile(page, room, &mut b, theme),
        // (large pictures to choose from, and a land one points at)
        "loading" | "welcome" | "result" | "symmetry" | "starts" | "repeat" => false,
        _ => listed(page, room, &mut b, theme),
    };
    if own {
        return Some(b.stage.done());
    }
    let inner = Room { w: right - left, h: low - top, ..*room };
    let what = usual::inside(page, &inner, theme, corner);
    b.stage.put(what, left, top, inner.w, inner.h);
    Some(b.stage.done())
}

/// Who stands on a page, and how much of its left they take.
fn figure(kind: &str) -> Option<(&'static str, f32)> {
    Some(match kind {
        "welcome" | "loading" => ("iv.boy-shows", 424.0),
        "options" | "topic" | "first-day" | "account" | "extras" | "preset" | "presets" | "controls" | "saves" | "replays" | "honours" | "credits" | "news" | "online" | "files" | "report" => ("iv.boy", 262.0),
        _ => return None,
    })
}

/// What opens below a choice: nothing but the names in a thin frame, no wider than it has to be. `None`: it says more than their
/// names, or fingers need more room.
fn choices(page: &Page, room: &Room) -> Option<Node> {
    let [part] = &page.parts[..] else { return None };
    let Body::Items(l) = &part.body else { return None };
    let seen = [Some(Sign::Person), Some(Sign::Moon), Some(Sign::Eye)];
    let stones = l.items.iter().map(|i| i.sign).eq(seen);
    let plain = |i: &Item| i.pic.is_none() && i.note.is_empty() && i.badge.is_empty() && !i.locked && (stones || i.sign.is_none());
    if room.finger > 0.0 || room.h < 700.0 || l.items.len() > 14 || !l.items.iter().all(plain) || !l.heads.is_empty() {
        return None;
    }
    let z = room.screen.h / 600.0;
    let longest = l.items.iter().map(|i| i.name.chars().count()).max().unwrap_or(0) as f32;
    let wide = (longest * 8.4 + if stones { 50.0 } else { 28.0 }).clamp(134.0, 280.0) * z;
    let one = |(n, i): (usize, &Item)| {
        let stone = ["iv.seen.online", "iv.seen.away", "iv.seen.invisible"].get(n).filter(|_| stones);
        let mut what: Vec<Node> = stone.map(|s| picture(id(s), 15.0 * z, 15.0 * z)).into_iter().collect();
        what.push(label(&i.name).times(0.86).lines(1).wide());
        let on = l.chosen == Some(n);
        board::acts(i, press(i.id, row(what).gap(6.0 * z)).look(if on { "pick-on" } else { "pick" })).chosen(on).height(Len::Units(24.0 * z))
    };
    Some(column(l.items.iter().enumerate().map(one).collect()).gap(0.0).width(Len::Units(wide)).look("list"))
}

/// The land of a map with nothing but its name over it. A press on it closes it again, with either button.
fn large(title: &str, land: Pic, room: &Room) -> Node {
    let w = (room.w * 0.86).min((room.h * 0.84) * LAND);
    let (w, h) = (w.round(), (w / LAND).round());
    let frame = stack(vec![picture(land, w - 4.0, h - 4.0).fitted(Fit::Land).anchor(0.5, 0.5), picture(id("iv.slant"), w, h).anchor(0.5, 0.5)]);
    let whole = press(BACK, frame.width(Len::Units(w)).height(Len::Units(h))).look("stone");
    column(vec![label(title).lines(1).tone(Tone::Accent).centered().wide(), whole]).gap(8.0).width(Len::Units(w)).look("bare")
}

/// A name in a line that has only room for so many units: all of it stands beside the list.
fn shortened(name: &str, room: f32) -> String {
    let wide = |c: char| if c as u32 >= 0x2e80 { 13.0 } else { 6.7 };
    if name.chars().map(wide).sum::<f32>() <= room {
        return name.into();
    }
    let mut left = room - 8.0;
    let kept: String = name.chars().take_while(|c| { left -= wide(*c); left >= 0.0 }).collect();
    format!("{}…", kept.trim_end())
}

/// The size of words that stand close: in lists, over fields and on small buttons.
const SMALL: f32 = 0.86;

/// Such a word in so much room (pixels of the original): smaller if it has to be.
fn fitting(name: &str, wide: f32, z: f32, theme: &Theme) -> Node {
    let needs = board::wide(name, Role::Label, theme) * SMALL / z;
    label(name).times(SMALL * (wide / needs.max(1.0)).clamp(0.6, 1.0)).lines(1)
}

/// Where everything stands on the pages of the maps, in pixels of the original: a field at the left, words or a list at the right of
/// it, the land below that, and the three kinds of maps in the upper corner.
struct Places {
    x: f32,
    /// The field at the left.
    left: f32,
    /// What stands beside it.
    info: f32,
    /// From here.
    at: f32,
    /// How high that is, and the kinds.
    rest: f32,
    land: (f32, f32),
    side: f32,
}

/// The first line and the height of these pages.
const FROM: f32 = 116.0;
const HIGH: f32 = 366.0;

impl Places {
    fn of(b: &Ground) -> Places {
        let across = (b.w - 150.0).min(880.0);
        let (x, w) = ((b.w - across) / 2.0, across - 82.0);
        // (on a narrow screen the names need the room more)
        let info = if w < 700.0 { w * 0.38 } else { (w * 0.42).min(340.0) };
        let left = w - info - 10.0;
        // (no larger on a wide screen: the room is for the words)
        let land = info.min(300.0);
        let high = (land / LAND).round();
        Places { x, left, info, at: x + left + 10.0, rest: HIGH - high - 10.0, land: (land, high), side: x + across - 72.0 }
    }

    /// Whether there is room for a line that is so high.
    fn fits(b: &Ground, room: &Room, line: f32) -> bool {
        !b.low && b.w >= 780.0 && line * b.z >= room.finger.max(31.0)
    }

    /// The land in its slanted frame, or a dark one that nobody knows.
    fn land(&self, b: &mut Ground, pic: Option<Pic>) -> (f32, f32) {
        let ((w, h), x, y) = (self.land, self.at, FROM + HIGH - self.land.1);
        match pic {
            Some(p) => b.ornament(picture(p, 1.0, 1.0).fitted(Fit::Land), x + 1.0, y + 1.0, w - 2.0, h - 2.0),
            _ => b.piece(COVERED, x + 1.0, y + 1.0, w - 2.0, h - 2.0),
        }
        b.piece("iv.slant", x, y, w, h);
        (x, y)
    }

    /// Which kinds there are: the game's three. `none`: this page is none of them.
    fn kinds(&self, b: &mut Ground, k: Option<&Pick>, none: bool) {
        let (z, step) = (b.z, (self.rest - 8.0) / 3.0);
        b.ornament(space().look("sunk"), self.side, FROM, 72.0, self.rest);
        let Some(k) = k else { return };
        for (n, name) in k.names.iter().enumerate() {
            let what = match n {
                _ if k.names.len() == 3 => ["single", "several", "random"][n],
                _ if n + 1 == k.names.len() => "random",
                _ => "several",
            };
            let (n_th, on) = (if what == "random" { 2 } else { n }, n == k.at && !none);
            let look = format!("iv.kind.{what}{}", if on { "-on" } else { "" });
            let lit = if on { String::new() } else { format!("iv.kind.{what}-lit") };
            let i = picture(id(&look), 60.0 * z, 40.0 * z).stages(&lit, "", "");
            let n = press(k.id.at(n), stack(vec![i.anchor(0.5, 0.5)]).fill()).picks(k.id, n, true).look("stone").help(name);
            b.put(n, self.side + 6.0, FROM + 4.0 + step * n_th as f32 + (step - 40.0) / 2.0, 60.0, 40.0);
        }
    }
}

/// One of several, as the game has it: a small word, below it the value in a well, and a stone at each side.
fn field_of(b: &mut Ground, e: &Entry, x: f32, y: f32, w: f32, theme: &Theme) {
    let z = b.z;
    b.put(fitting(&e.name, w - 4.0, z * 1.08, theme).tone(Tone::Note).centered().wide(), x, y, w, 15.0);
    b.ornament(space().plate(Plate::Field), x + 16.0, y + 16.0, w - 32.0, 24.0);
    if let Value::Choice { names, at } = &e.value {
        let c = Node::new(Kind::Choice { names: names.clone(), at: *at, open: false, tabs: false }).id(e.id);
        b.put(c.off(e.off).help(&e.help), x - 6.0, y + 16.0, w + 12.0, 24.0);
    }
}

/// What somebody types, as [`field_of`] has what they choose.
fn written(b: &mut Ground, e: &Entry, x: f32, y: f32, w: f32, theme: &Theme) {
    let Value::Text { text, hint, most } = &e.value else { return };
    b.put(fitting(&e.name, w - 4.0, b.z * 1.08, theme).tone(Tone::Note).centered().wide(), x, y, w, 15.0);
    b.put(field(text, hint, *most).id(e.id).off(e.off).centered().wide(), x + 16.0, y + 16.0, w - 32.0, 24.0);
}

/// A sign to press at the end of such a well, where a choice has its stones. (What it does is seen at once, so nothing is said
/// about it, and the sign of its key takes no room from it.)
fn beside(b: &mut Ground, i: &Item, what: Node, at: f32, y: f32) {
    let quiet = Item { help: "".into(), note: "".into(), ..i.clone() };
    let n = press(i.id, stack(vec![what.anchor(0.5, 0.5)]).fill()).look("stone").hint_over();
    b.put(board::acts(&quiet, n), at - 13.0, y + 13.0, 26.0, 30.0);
}

/// A line that is cut in, between two groups.
fn between(b: &mut Ground, x: f32, y: f32, w: f32) {
    let one = 1.0 / b.z.min(1.0);
    b.ornament(space().look("cut"), x, y, w, one);
    b.ornament(space().look("cut-lit"), x, y + one, w, one);
}

/// The page of the random maps: on the left everything there is to set, on the right those that were played last, and the land.
fn chance(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    // (our own generator has a page like the others, too)
    let Some(Body::Options(all)) = page.part("main").filter(|b| matches!(b, Body::Options(l) if l.iter().any(|e| e.id == id("key-preview")))) else { return false };
    let fields: Vec<&Entry> = all.iter().filter(|e| matches!(e.value, Value::Choice { .. })).collect();
    let [generator, size, mirror, land, ores, goods, goal, players, peace] = fields[..] else { return false };
    if !Places::fits(b, room, 24.0) {
        return false;
    }
    let (p, z) = (Places::of(b), b.z);
    let (x, l) = (p.x, p.left);
    b.ornament(space().look("sunk"), x, FROM, l, HIGH);

    // (the rows and what is typed below them share the height)
    let line = |n: usize| 132.0 + 54.0 * n as f32;
    let a = (l - 28.0) / 2.0;
    let (f, at) = (a - 8.0, |n: usize| x + 14.0 + n as f32 * a);
    for (n, e) in [generator, size, mirror, land, ores, goods, goal].into_iter().enumerate() {
        field_of(b, e, at(n % 2), line(n / 2), f, theme);
    }
    let half = f / 2.0 - 3.0;
    field_of(b, players, at(1), line(3), half - 11.0, theme);
    field_of(b, peace, at(1) + half - 5.0, line(3), half + 11.0, theme);
    between(b, x + 12.0, 351.0, l - 24.0);

    // what is typed, in the wells of the page: before the number the map before, behind it the next or the die; before the
    // key what brings one here, if there is one, and behind it what takes it along
    let button = |slot: &str, name: &str| match page.part(slot) {
        Some(Body::Items(l)) => l.items.iter().find(|i| i.id == id(name)),
        _ => None,
    };
    let mut typed = all.iter().filter(|e| matches!(e.value, Value::Text { .. }));
    let (from, w) = (x + 14.0, 2.0 * a - 8.0);
    let (before, behind) = (from + 6.0, from + w - 6.0);
    let (y, low) = (365.0, 419.0);
    if let Some(e) = typed.next() {
        written(b, e, from, y, w, theme);
        for (name, at) in [("undo", before), ("reseed", behind)] {
            let Some(i) = button("act", name) else { continue };
            match i.sign {
                Some(Sign::Dice) => beside(b, i, picture(id("iv.dice"), 24.0 * z, 24.0 * z).stages("iv.dice-lit", "", ""), at + AWAY, y),
                // (as large as the stones of a choice are, and where they are)
                s => beside(b, i, sign(s.unwrap_or(Sign::Left), 30.0), at, y),
            }
        }
    }
    match (typed.next(), button("more", "copy")) {
        (Some(e), _) => written(b, e, from, low, w, theme),
        // (our own maps have no key, but a text with all of it)
        (_, Some(i)) => {
            b.put(fitting(&i.name, w - 4.0, z * 1.08, theme).tone(Tone::Note).centered().wide(), from, low, w, 15.0);
            b.ornament(space().plate(Plate::Field), from + 16.0, low + 16.0, w - 32.0, 24.0);
            b.put(fitting(&i.note, w - 60.0, z, theme).centered().wide(), from + 30.0, low + 16.0, w - 60.0, 24.0);
        }
        _ => {}
    }
    for (name, usual, at) in [("paste", Sign::Paste, before), ("copy", Sign::Copy, behind + AWAY)] {
        let i = button("more", name);
        let done = i.is_some_and(|i| i.sign == Some(Sign::Check));
        let one = |s: Sign, seen: bool| {
            let of = KEY_SIGNS.iter().find(|k| k.1 == s).map_or("", |k| k.0);
            picture(id(of), 22.0 * z, 22.0 * z).stages(&format!("{of}-lit"), "", "").fades(id(name).at(s as usize), seen).anchor(0.5, 0.5)
        };
        let what = stack(vec![one(usual, i.is_some() && !done), one(Sign::Check, done)]);
        match i {
            Some(i) => beside(b, i, what, at, low),
            // (it fades where it was)
            None => b.ornament(what, at - 13.0, low + 13.0, 26.0, 30.0),
        }
    }

    // those that were played last: a press brings all their settings back
    b.ornament(space().look("sunk"), p.at, FROM, p.info, p.rest);
    if page.part("recent").is_none()
        && let Some(i) = page.aside.first()
    {
        // (nobody has played one yet)
        b.put(fitting(&i.name, p.info - 28.0, z, theme).tone(BLUE), p.at + 14.0, FROM + 5.0, p.info - 28.0, 20.0);
        b.put(note(&i.help).times(SMALL).lines(4), p.at + 14.0, FROM + 30.0, p.info - 28.0, 60.0);
    }
    if let Some(Body::Items(list)) = page.part("recent") {
        let slim = p.info < 300.0;
        let cells: &[(usize, f32, f32)] = if slim { &[(1, 110.0, 44.0), (2, 64.0, 44.0)] } else { &[(1, 182.0, 50.0), (2, 132.0, 54.0), (3, 78.0, 58.0)] };
        for (n, h) in list.titles.iter().enumerate().take(cells.len() + 1).filter(|(n, _)| *n < 3) {
            let (at, w) = cells.iter().find(|c| c.0 == n).map_or((p.info - 14.0, p.info - 28.0 - cells[0].1), |c| (c.1, c.2));
            let name = fitting(&h.name, w - 6.0, z, theme).tone(BLUE);
            b.put(if n == 0 { name } else { name.centered().wide() }, p.at + p.info - at, FROM + 5.0, w, 20.0);
        }
        let (items, chosen, many) = (list.items.clone(), list.chosen, ((p.rest - 34.0) / 26.0).floor());
        let (info, over) = (p.info, cells.to_vec());
        let mut lines = rows(list.id, items.len(), 25.0 * z, move |n| {
            let i = &items[n];
            // (a key is no use if it is cut: where there is less room it has that of the picture)
            let land_w = if slim { 6.0 } else { 32.0 };
            let land = i.pic.filter(|_| !slim).map_or_else(space, |p| picture(p, 28.0 * z, 16.0 * z).fitted(Fit::Land)).width(Len::Units(land_w * z));
            let name = info - over[0].1 - land_w - 16.0;
            let mut what = vec![land, label(&shortened(&i.name, name)).times(SMALL).lines(1).width(Len::Units(name * z))];
            for (k, (n, at, w)) in over.iter().enumerate() {
                let next = over.get(k + 1).map_or(at - w, |c| at - c.1);
                let cell = label(i.cells.get(n - 1).map_or("", |c| &**c)).times(if *n == 3 { 0.76 } else { SMALL }).lines(1).centered();
                what.push(row(vec![cell.wide()]).width(Len::Units(next.max(*w) * z)));
            }
            board::acts(i, press(i.id, row(what).gap(0.0)).look("line")).chosen(chosen == Some(n))
        })
        .gap(z);
        if let Kind::Rows(r) = &mut lines.kind {
            (r.ids, r.chosen, r.steady, r.dense) = (list.items.iter().map(|i| i.id).collect(), list.chosen, true, true);
        }
        b.put(lines, p.at + 7.0, FROM + 26.0, p.info - 10.0, many * 26.0);
    }

    let Some(Body::Story { title, text, pic }) = page.part("story") else { return true };
    let (left, top) = p.land(b, *pic);
    // (what people call a match like that stands in the corner that the slanted land leaves free)
    b.put(fitting(title, p.land.0 * 0.29, z * 1.45, theme).tone(Tone::Is(GOLD)), left + 2.0, top + 2.0, p.land.0 * 0.29, 24.0);
    if let Some((e, on)) = all.iter().find_map(|e| if let Value::Switch(on) = e.value { Some((e, on)) } else { None }) {
        let w = p.land.0;
        b.put(row(vec![switch(on).id(e.id).help(&e.help), fitting(&e.name, w - 44.0, z, theme).wide()]).gap(6.0 * z), left + 2.0, top + p.land.1 + 4.0, w, 28.0);
    }
    if !text.is_empty() {
        // (beside the plate with the stones there is room for a few words)
        b.put(note(text).times(SMALL * 0.94).lines(3), x + 16.0, top + p.land.1 + 5.0, l - 32.0, 46.0);
    }
    if let Some(Body::Pick(k)) = page.part("folders") {
        p.kinds(b, Some(k), false);
    }
    true
}

/// The game's golden corners around what is chosen.
fn corners(b: &mut Ground, x: f32, y: f32, w: f32, h: f32) {
    // (over the button, not below it as an ornament would be)
    b.put(space().look("corners"), x - 4.0, y - 4.0, w + 8.0, h + 8.0);
}

/// A choice that opens a list below it: its name, and the value in a well. A list of rules, or a pick.
fn opener(b: &mut Ground, (at, name, value, help, off): (Id, &str, &str, &str, bool), x: f32, y: f32, w: f32, theme: &Theme) {
    let z = b.z;
    b.put(fitting(name, w - 4.0, z * 1.08, theme).tone(Tone::Note), x + 2.0, y, w - 2.0, 15.0);
    let what = row(vec![fitting(value.trim_end(), w - 40.0, z, theme).wide(), sign(Sign::Down, 14.0 * z)]).gap(2.0 * z);
    b.put(press(at, what).plate(Plate::Field).off(off).help(help), x, y + 15.0, w, 26.0);
}

/// The number of whoever plays, in their colour: whoever may choose the people or the team of a place chooses its colour with a press on
/// it. (It is also behind the name, with all there is to say about the place.)
fn colour(p: &Person) -> Option<Node> {
    let Some(Cell::Place { number, color }) = p.cells.first() else { return None };
    let mine = [id(&format!("tribe:{number}")), id(&format!("team:{number}"))];
    let of = |c: &Cell| if let Cell::Press { id, .. } = c { mine.contains(id) } else { false };
    let name = p.cells.iter().find_map(|c| if let Cell::Press { name, .. } | Cell::Name(name) = c { Some(name.clone()) } else { None })?;
    p.cells.iter().any(of).then(|| press(id(&format!("color:{number}")), row(vec![disc(*color, *number)])).plate(Plate::Quiet).pad(-12.0, 0.0).help(&name))
}

/// The signs of the computer players say how strong they are, and a press on one goes on to the next strength, as in the
/// original. Where one plays at the place of whoever sits here (the page that shows it), the mouse stands beside its sign.
fn strengths(mut n: Node, t: &People) -> Node {
    let strong = |c: &Cell| if let Cell::Sign(s @ (Sign::Easy | Sign::Fair | Sign::Hard | Sign::Classic)) = c { Some(*s) } else { None };
    for p in &t.rows {
        let Some((at, s)) = p.cells.iter().enumerate().find_map(|(at, c)| Some((at, strong(c)?))) else { continue };
        let Some(cell) = n.kids.iter_mut().find(|k| k.id == p.id).and_then(|k| k.kids.get_mut(at)) else { continue };
        // (at the right end of the line)
        let mut all = vec![space().wide(), sign(s, 34.0), space().width(Len::Units(10.0))];
        if p.seat.is_some() {
            all.splice(1..1, [sign(Sign::Mouse, 34.0), space().width(Len::Units(6.0))]);
        }
        let all = row(all).gap(0.0);
        // (whoever may choose the team of a place may choose who plays there)
        let team = p.cells.iter().find_map(|c| if let Cell::Press { id: i, .. } = c { (1..=t.rows.len()).find(|n| *i == id(&format!("team:{n}"))) } else { None });
        let name = p.cells.iter().find_map(|c| if let Cell::Press { name, .. } | Cell::Name(name) = c { Some(name.clone()) } else { None });
        *cell = match team {
            Some(n) => press(id(&format!("strength:{n}")), all).plate(Plate::Quiet).pad(0.0, 0.0).help(name.as_deref().unwrap_or_default()),
            None => all,
        };
    }
    n
}

/// A match before it begins: who plays, on the left; the map on the right; what is said, or to be known, below.
fn lobby(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    if !Places::fits(b, room, 26.0) || b.h > 640.0 {
        return false;
    }
    let z = b.z;
    let across = (b.w - 150.0).min(880.0);
    let x = (b.w - across) / 2.0;
    let info = if across < 700.0 { 200.0 } else { 262.0 };
    let l = across - info - 12.0;
    let pick = |slot: &str| if let Some(Body::Pick(k)) = page.part(slot) { Some(k) } else { None };
    let (mut y, chat) = (108.0, page.part("chat").is_some());

    // what the match is like: every line opens its list
    // (as on the page of random maps: a stone at each side goes on to the next)
    enum Asked<'a> {
        Steps(Entry),
        Opens(Id, &'a str, &'a str, &'a str, bool),
    }
    let mut fields: Vec<Asked> = Vec::new();
    let (mut more, mut others) = (None, Vec::new());
    if let Some(Body::Options(all)) = page.part("rules") {
        for e in all.iter() {
            match &e.value {
                Value::Press(says) if e.id == id("more-rules") => more = Some((e, says)),
                Value::Press(says) => fields.push(Asked::Opens(e.id, &e.name, says, &e.help, e.off)),
                Value::Choice { .. } => fields.push(Asked::Steps(e.clone())),
                _ => others.push(e),
            }
        }
    }
    let stepped = |k: &Pick| Asked::Steps(Entry { help: k.help.clone(), ..Entry::new(k.id, &k.name, "", Value::Choice { names: k.names.clone(), at: k.at }) });
    fields.extend(["level", "open"].into_iter().filter_map(pick).map(stepped));
    if !others.is_empty() {
        return false;
    }
    // (three beside each other, if what is chosen can be read there)
    let widest = fields.iter().filter_map(|f| if let Asked::Steps(e) = f { e.value.chosen() } else { None });
    let widest = widest.map(|c| board::wide(c.trim_end(), Role::Label, theme) * 0.78 / z).fold(0.0, f32::max) + 48.0;
    let per = if l < 500.0 || widest > (l - 12.0) / 3.0 { 2 } else { 3 };
    let w = (l - 6.0 * (per - 1) as f32) / per as f32;
    let place = |n: usize| (x + (n % per) as f32 * (w + 6.0), 42.0 * (n / per) as f32);
    let count = fields.len();
    for (n, f) in fields.into_iter().enumerate() {
        let (left, down) = place(n);
        match f {
            Asked::Steps(e) => field_of(b, &e, left, y + down, w, theme),
            Asked::Opens(at, name, value, help, off) => opener(b, (at, name, value, help, off), left, y + down, w, theme),
        }
    }
    if let Some((e, says)) = more {
        let (left, down) = place(count);
        // (how many are changed; the words for that have no room here)
        let many: String = says.chars().filter(char::is_ascii_digit).collect();
        let name = if many.is_empty() { e.name.to_string() } else { format!("{} ({many})", e.name) };
        b.put(press(e.id, row(vec![fitting(&name, w - 20.0, z, theme).centered().wide()])).look("act").off(e.off).help(&e.help), left, y + down + 15.0, w, 26.0);
    }
    y += 42.0 * (count + usize::from(more.is_some())).div_ceil(per) as f32 + 6.0;

    // who plays
    let end = if chat { 402.0 } else { 536.0 };
    let broad = |y: f32| if y > PLATE.1 - 6.0 { (b.w - PLATE.0 - 6.0 - x).min(l) } else { l };
    let people = broad(end);
    b.ornament(space().look("sunk"), x, y, people, end - y);
    // (nothing but signs in the last column: it is as narrow as they are, and there on every screen)
    let people_of = |t: &People| {
        let mut t = t.clone();
        if let Some(c) = t.columns.last_mut().filter(|_| t.rows.iter().all(|r| matches!(r.cells.last(), Some(Cell::Sign(_) | Cell::Empty)))) {
            (c.w, c.least) = (Len::Units(124.0), 124.0);
        }
        t
    };
    match (page.part("people"), page.part("story")) {
        (Some(Body::People(t)), _) => {
            let t = &people_of(t);
            b.put(scroll(page.id.at(3), strengths(wusel_ui::skin::people_with(t, &colour), t).height(Len::Fit)), x + 8.0, y + 6.0, people - 14.0, end - y - 12.0)
        }
        (_, Some(Body::Story { title, text, .. })) => b.put(column(vec![label(title).tone(Tone::Accent).lines(2), rich(text).times(SMALL)]).gap(6.0), x + 14.0, y + 10.0, people - 28.0, end - y - 20.0),
        _ => {}
    }

    // what is said
    if let Some(Body::Story { text, .. }) = page.part("chat") {
        let (w, top) = (b.w - PLATE.0 - 6.0 - x, 410.0);
        b.ornament(space().look("sunk"), x, top, w, 126.0);
        let say = if let Some(Body::Search { id, text, hint }) = page.part("say") { Some((*id, text, hint)) } else { None };
        b.put(scroll(page.id.at(4), rich(text).times(SMALL)).at_end(), x + 12.0, top + 8.0, w - 20.0, if say.is_some() { 80.0 } else { 110.0 });
        if let Some((at, text, hint)) = say {
            b.put(field(text, hint, 120).id(at).wide(), x + 10.0, top + 92.0, w - 20.0, 27.0);
        }
    }

    // the map, and below it what else there is to know and to do
    let left = x + l + 12.0;
    let high = (info / LAND).round();
    if let Some(Body::Items(m)) = page.part("map")
        && let Some(i) = m.items.first()
    {
        match i.pic {
            Some(p) => b.ornament(picture(p, 1.0, 1.0).fitted(Fit::Land), left + 1.0, 113.0, info - 2.0, high - 2.0),
            _ => b.piece(COVERED, left + 1.0, 113.0, info - 2.0, high - 2.0),
        }
        b.piece("iv.slant", left, 112.0, info, high);
        let name = fitting(&i.name, info, z, theme).tone(Tone::Accent);
        b.put(name.centered().wide(), left, 116.0 + high, info, 20.0);
        if page.part("people").is_some() {
            b.put(note(&i.note).times(SMALL).lines(1).brief().centered().wide(), left, 136.0 + high, info, 18.0);
        }
        let word = page.aside.iter().find(|a| a.id == id("maps")).map_or(&i.name, |a| &a.name);
        b.put(board::acts(i, press(i.id, row(vec![fitting(word, 140.0, z, theme).centered().wide()])).look("act")), left + info / 2.0 - 80.0, 158.0 + high, 160.0, 28.0);
    }
    let mut below = Vec::new();
    for slot in ["door", "more"] {
        if let Some(Body::Items(l)) = page.part(slot) {
            below.extend(l.items.iter().map(|i| board::acts(i, press(i.id, row(vec![label(&i.name).times(SMALL).lines(1).brief().centered().wide()])).look("act")).height(Len::Units(26.0 * z)).help(if i.help.is_empty() { &i.note } else { &i.help })));
        }
    }
    if !page.note.is_empty() {
        below.push(rich(&page.note).times(SMALL).centered());
    }
    let (top, one) = (192.0 + high, below.len() == 1);
    if !below.is_empty() {
        let all = column(below).gap(3.0 * z);
        // (a few words need no bar)
        b.put(if one { all } else { scroll(page.id.at(2), all).steady() }, left, top, info, PLATE.1 - 4.0 - top);
    }
    true
}

/// A list in close lines: a small picture, the name, and at the right what there is to know of it.
fn dense(list: &Items, wide: f32, z: f32, theme: &Theme) -> Node {
    let (items, chosen) = (list.items.clone(), list.chosen);
    let pics = items.iter().any(|i| i.pic.is_some());
    let signs = items.iter().any(|i| i.sign.is_some());
    // (as much for the names as the longest needs, and the rest for what is said about them)
    let of = |s: &str| board::wide(s, Role::Label, theme) * SMALL / z;
    let before = 24.0 + if pics { 32.0 } else { 0.0 } + if signs { 20.0 } else { 0.0 };
    let longest = items.iter().map(|i| of(&i.name)).fold(0.0, f32::max) + 10.0;
    let noted = items.iter().any(|i| !i.note.is_empty());
    let name = if noted { longest.clamp((wide - before) * 0.4, (wide - before) * 0.66) } else { wide - before };
    let badges = items.iter().any(|i| !i.badge.is_empty());
    let mut all = rows(list.id, items.len(), 25.0 * z, move |n| {
        let i = &items[n];
        let mut what = Vec::new();
        if pics {
            let fit = if i.map { Fit::Land } else { Fit::Cover };
            what.push(i.pic.map_or_else(space, |p| picture(p, 28.0 * z, 16.0 * z).fitted(fit)).width(Len::Units(32.0 * z)));
        }
        if signs {
            what.push(row(vec![i.sign.map_or_else(space, |s| sign(s, 15.0 * z))]).width(Len::Units(20.0 * z)));
        }
        what.push(label(&i.name).times(SMALL).lines(1).brief().width(Len::Units(name * z)));
        if let Some(p) = i.progress {
            what.push(progress(p).wide());
        } else if noted {
            what.push(note(&i.note).times(SMALL).lines(1).brief().right().wide());
            what.push(space().width(Len::Units(6.0 * z)));
        }
        if badges && !i.badge.is_empty() {
            what.push(space().width(Len::Units(8.0 * z)));
            what.push(label(&i.badge).times(SMALL).tone(Tone::Accent).lines(1).width(Len::Fit));
        }
        board::acts(i, press(i.id, row(what).gap(0.0)).look("line")).chosen(chosen == Some(n))
    })
    .gap(z);
    if let Kind::Rows(r) = &mut all.kind {
        (r.ids, r.chosen, r.steady, r.dense) = (list.items.iter().map(|i| i.id).collect(), list.chosen, true, true);
    }
    all
}

/// How wide a button has to be for its word.
fn needs(name: &str, z: f32, theme: &Theme) -> f32 {
    board::wide(name, Role::Label, theme) * SMALL / z + 30.0
}

/// How many lines [`buttons_from`] takes for them.
fn lines_of(all: &[&Item], wide: f32, z: f32, theme: &Theme) -> usize {
    let (mut at, mut lines) = (0.0, 1);
    for i in all {
        let w = (needs(&i.name, z, theme) + if i.sign.is_some() { 20.0 } else { 0.0 }).clamp(84.0, wide);
        if at > 0.0 && at + w > wide {
            (at, lines) = (0.0, lines + 1);
        }
        at += w + 6.0;
    }
    lines
}

/// The parts of a page above it: side by side and equally wide, or where a name needs more, each as wide as its own and in as
/// many lines as that takes. The answer: how high that is.
fn parts_above(b: &mut Ground, k: &Pick, x: f32, y: f32, across: f32, most: f32, theme: &Theme) -> f32 {
    let (z, count) = (b.z, k.names.len().max(1) as f32);
    let each = (across - 6.0 * (count - 1.0)) / count;
    let all: Vec<f32> = k.names.iter().map(|n| needs(n, z, theme) + 6.0).collect();
    let longest = all.iter().copied().fold(0.0, f32::max);
    let (mut at, mut down) = (x, 0.0);
    for (n, name) in k.names.iter().enumerate() {
        let w = if longest <= each { each.min(longest.max(most)) } else { all[n].min(across) };
        if at > x && at + w > x + across + 0.5 {
            (at, down) = (x, down + 31.0);
        }
        b.put(press(k.id.at(n), row(vec![fitting(name, w - 20.0, z, theme).centered().wide()])).picks(k.id, n, k.tabs).look("act").help(name), at, y + down, w, 27.0);
        if n == k.at {
            corners(b, at, y + down, w, 27.0);
        }
        at += w + 6.0;
    }
    down + 27.0
}

/// Buttons as wide as their words, line by line from the left. The answer: how many lines there are.
fn buttons_from(b: &mut Ground, all: &[&Item], (x, y): (f32, f32), wide: f32, theme: &Theme) -> usize {
    let z = b.z;
    let (mut at, mut line) = (0.0, 0);
    for i in all {
        let all = needs(&i.name, z, theme) + if i.sign.is_some() { 20.0 } else { 0.0 };
        let w = all.clamp(84.0, wide);
        if at > 0.0 && at + w > wide {
            (at, line) = (0.0, line + 1);
        }
        let mut what: Vec<Node> = i.sign.map(|s| sign(s, 15.0 * z)).into_iter().collect();
        let word = fitting(&i.name, w - 24.0 - if i.sign.is_some() { 20.0 } else { 0.0 }, z, theme);
        // (one that has no room at all says the rest to whoever is at it)
        what.push(if all > wide { word.brief() } else { word }.centered().wide());
        b.put(board::acts(i, press(i.id, row(what).gap(4.0 * z)).look("act")), x + at, y + 29.0 * line as f32, w, 26.0);
        at += w + 6.0;
    }
    if all.is_empty() { 0 } else { line + 1 }
}

/// All pages with a list and what there is to say about whatever is chosen in it, and those with settings: built like those of
/// the maps. `false`: it has something else, or this screen has no room for it.
fn listed(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    if !Places::fits(b, room, 25.0) || b.h > 640.0 {
        return false;
    }
    let z = b.z;
    let across = (b.w - 150.0).min(880.0);
    let x = (b.w - across) / 2.0;
    // first everything finds its place, for a page with anything else is not for here
    let mut middle: Option<&Body> = None;
    let (mut tabs, mut story, mut typed, mut opened, mut buttons, mut lines, mut help) = (None, None, Vec::new(), Vec::new(), Vec::new(), None, None);
    for p in &page.parts {
        match (p.slot, &p.body) {
            // (what one presses first, over a list)
            ("list", body @ Body::Items(_)) if matches!(middle, Some(Body::Items(_))) => {
                if let Some(Body::Items(l)) = middle.replace(body) {
                    buttons.extend(l.items.iter());
                }
            }
            (_, Body::Pick(k)) if k.tabs && tabs.is_none() => tabs = Some(k),
            (_, Body::Pick(k)) => opened.push(k),
            ("list" | "main", body @ (Body::Items(_) | Body::Options(_))) if middle.is_none() => middle = Some(body),
            ("main", body @ Body::Own(_)) if &*page.kind == "report" => middle = Some(body),
            ("story", body @ (Body::Story { .. } | Body::Own(_))) => story = Some(body),
            (_, Body::Search { id, text, hint }) => typed.push((*id, text, hint)),
            ("act", Body::Items(l)) => buttons.extend(l.items.iter().skip(1)),
            (_, Body::Items(l)) => buttons.extend(l.items.iter()),
            (_, Body::Options(all)) if lines.is_none() => lines = Some(all),
            (_, Body::Explain(n)) => help = Some(*n),
            _ => return false,
        }
    }
    // (a few ways to begin are buttons)
    if let Some(Body::Items(l)) = middle
        && story.is_some()
        && l.items.iter().all(|i| i.rank != Rank::Normal)
    {
        buttons.splice(0..0, l.items.iter());
        middle = None;
    }
    if middle.is_none() && story.is_none() || typed.len() > 2 || lines.is_some() && story.is_none() {
        return false;
    }
    // (what somebody presses to begin with, as large pictures, is a page of its own)
    if let Some(Body::Items(l)) = middle
        && (!l.heads.is_empty() || !l.titles.is_empty() || l.items.iter().any(|i| i.rank != Rank::Normal))
    {
        return false;
    }

    // the parts of the page: a few of them side by side above it, many one below the other at the left
    let settings = matches!(middle, Some(Body::Options(_)));
    let (mut left, mut top) = (x, FROM);
    if let Some(k) = tabs {
        if settings && k.names.len() > 3 {
            let longest = k.names.iter().map(|n| board::wide(n, Role::Label, theme) * SMALL / z).fold(0.0, f32::max);
            let w = (longest + 46.0).clamp(130.0, across * 0.3);
            // (as many buttons as there are parts, over the whole height)
            let gap = ((HIGH + 4.0) / k.names.len() as f32 - 30.0).clamp(4.0, 16.0);
            let one = |(n, name): (usize, &std::rc::Rc<str>)| {
                let what = row(vec![fitting(name, w - 36.0, z, theme).centered().wide()]);
                press(k.id.at(n), what).picks(k.id, n, true).look(if n == k.at { "act-on" } else { "act" }).height(Len::Units(30.0 * z)).help(name)
            };
            let all = column(k.names.iter().enumerate().map(one).collect()).gap(gap * z);
            b.put(scroll(page.id.at(6), all), x, FROM, w, HIGH + 4.0);
            left += w + 10.0;
        } else {
            top += parts_above(b, k, x, 108.0, across, 200.0, theme);
        }
    }
    let end = FROM + HIGH;
    let whole = x + across - left;
    let info = match (&middle, &story) {
        (_, None) => 0.0,
        (None, _) => whole,
        (Some(Body::Options(_)), _) => whole * 0.42,
        _ if across < 700.0 => whole * 0.42,
        _ => whole * 0.45,
    };
    let l = if middle.is_none() { 0.0 } else { whole - info - if info > 0.0 { 10.0 } else { 0.0 } };

    // what is looked for, and what narrows the list down
    let mut inner = top + 8.0;
    {
        let l = if middle.is_some() { l } else { whole };
        b.ornament(space().look("sunk"), left, top, l, end - top);
        let mut from = left + 10.0;
        let each = (l - 20.0 - 6.0 * (typed.len() + opened.len()).saturating_sub(1) as f32) / (typed.len() + opened.len()).max(1) as f32;
        let named = opened.iter().any(|k| !k.name.is_empty());
        let down = if named { 15.0 } else { 0.0 };
        for (at, text, hint) in &typed {
            b.put(field(text, hint, 60).id(*at).wide(), from, inner + down, each, 26.0);
            from += each + 6.0;
        }
        for k in &opened {
            let now = k.names.get(k.at).map_or("", |n| &**n);
            opener(b, (k.id, &k.name, now, &k.help, false), from, inner + down - 15.0, each, theme);
            from += each + 6.0;
        }
        if !typed.is_empty() || !opened.is_empty() {
            inner += 32.0 + down;
        }
    }
    if let Some(body) = middle {
        let high = end - inner - 9.0;
        match body {
            Body::Items(list) => {
                let many = (high / 26.0).floor() * 26.0;
                b.put(dense(list, l - 28.0, z, theme), left + 8.0, inner, l - 12.0, many);
            }
            Body::Options(all) => b.put(scroll(page.id.at(7), settings_of(all, l - 36.0, z, theme)).steady(), left + 14.0, inner, l - 18.0, high),
            Body::Own(f) => b.put(f(&Room { w: (l - 24.0) * z, h: high * z, ..*room }), left + 12.0, inner, l - 24.0, high),
            _ => {}
        }
    }

    // what there is to say, and below it the picture
    let at = x + across - info;
    if let Some(body) = story {
        let pic = if let Body::Story { pic, .. } = body { *pic } else { None };
        let is_land = matches!(middle, Some(Body::Items(l)) if l.chosen.or(Some(0)).and_then(|n| l.items.get(n)).is_some_and(|i| i.map));
        let (w, h) = if is_land { (info.min(300.0), (info.min(300.0) / LAND).round()) } else { (info.min(300.0), (info.min(300.0) * 0.56).round()) };
        let top = if middle.is_some() { top } else { inner - 8.0 };
        let words = if pic.is_some() { end - top - h - 10.0 } else { end - top };
        if middle.is_some() {
            b.ornament(space().look("sunk"), at, top, info, words);
        }
        let wide = info - 22.0;
        let mut said = match body {
            Body::Story { title, text, .. } => {
                let (facts, tale) = text.split_once("\n\n").unwrap_or((text, ""));
                let mut said = vec![label(title).lines(3).tone(Tone::Accent), rich(facts).times(SMALL)];
                if !tale.is_empty() {
                    said.push(space().look("between").wide().height(Len::Units(z.max(1.0))));
                    said.push(rich(tale.trim()).times(SMALL));
                }
                said
            }
            Body::Own(f) => vec![f(&Room { w: wide * z, h: words * z, ..*room })],
            _ => Vec::new(),
        };
        if let Some(all) = lines {
            said.push(settings_of(all, wide - 14.0, z, theme));
        }
        b.put(scroll(page.id.at(1), column(said).gap(5.0 * z)).steady(), at + 13.0, top + 9.0, wide, words - 18.0);
        if let Some(p) = pic {
            let (left, from) = (at, end - h);
            if is_land {
                b.ornament(picture(p, 1.0, 1.0).fitted(Fit::Land), left + 1.0, from + 1.0, w - 2.0, h - 2.0);
                b.piece("iv.slant", left, from, w, h);
            } else {
                b.ornament(space().look("sunk"), left, from, w, h);
                b.ornament(picture(p, 1.0, 1.0).fitted(Fit::Whole), left + 5.0, from + 5.0, w - 10.0, h - 10.0);
            }
        }
    }

    // what can be done, below the list, and what is said about whatever somebody is at
    let foot = if settings && left > x { end + 18.0 } else { end + 8.0 };
    let wide = b.w - PLATE.0 - 8.0 - x;
    let many = buttons_from(b, &buttons, (x, foot), wide, theme);
    if many < 2 {
        // (the shadow of the buttons belongs to them)
        let y = foot + 29.0 * many as f32 + if many > 0 { 4.0 } else { 0.0 };
        let free = 546.0 - y;
        // (what is said about the page, until somebody is at something)
        if !page.note.is_empty() {
            b.put(note(&page.note).times(SMALL).lines(2).brief(), x + 2.0, y, wide - 4.0, free);
        } else if help.is_some() {
            b.put(explain(2), x + 2.0, y, wide - 4.0, free);
        }
    }
    true
}

/// The width of a page in the middle of the board, and where it begins.
fn across(b: &Ground) -> (f32, f32) {
    let w = (b.w - 150.0).min(880.0);
    ((b.w - w) / 2.0, w)
}

/// This page has the room its pictures need.
fn has_room(b: &Ground, room: &Room, line: f32) -> bool {
    Places::fits(b, room, line) && b.h <= 640.0
}

/// A gold button with a word, as the game has it.
fn gold(b: &mut Ground, i: &Item, x: f32, y: f32, w: f32, h: f32, theme: &Theme) {
    let word = fitting(&i.name, w - 20.0, b.z, theme).centered().wide();
    b.put(board::acts(i, press(i.id, row(vec![word])).look("act")), x, y, w, h);
}

/// The same for parts of a page side by side: the one that is open is yellow and pressed.
fn tabs_row(b: &mut Ground, k: &Pick, x: f32, y: f32, wide: f32, theme: &Theme) {
    let a = (wide + 6.0) / k.names.len().max(1) as f32;
    for (n, name) in k.names.iter().enumerate() {
        let on = n == k.at;
        let word = fitting(name, a - 26.0, b.z, theme).centered().wide();
        let node = press(k.id.at(n), row(vec![word])).picks(k.id, n, true).look(if on { "act-on" } else { "act" }).help(name);
        b.put(node, x + n as f32 * a, y, a - 6.0, 28.0);
    }
}

/// What the campaigns belong to, or the campaigns of one of these: a picture of the game, its name, and how far one is.
fn campaigns(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    let Some(Body::Items(all)) = page.part("main") else { return false };
    if !has_room(b, room, 26.0) || all.items.is_empty() || all.items.len() > 9 {
        return false;
    }
    let z = b.z;
    let (count, mid) = (all.items.len(), b.w / 2.0);
    let own = |i: &Item| {
        let named = CAMPAIGNS.iter().find(|c| i.id == id(&format!("campaign:s4:{}", c.0))).map(|c| format!("iv.camp.{}", c.0));
        named.or_else(|| (page.part("level").is_some() && !i.badge.is_empty() && &*i.badge != "0").then(|| format!("iv.camp.pack-{}", i.badge)))
    };
    let card = |b: &mut Ground, i: &Item, x: f32, y: f32, w: f32, h: f32| {
        // (a long name takes two lines, and the picture is that much lower)
        let long = board::wide(&i.name, Role::Label, theme) * SMALL / z > w - 24.0;
        let high = h - if long { 74.0 } else { 58.0 };
        let pic = match own(i) {
            Some(name) => picture(id(&name), (w - 26.0) * z, high * z).fitted(Fit::Whole),
            None => i.pic.map_or_else(space, |p| picture(p, (w - 26.0) * z, high * z).fitted(Fit::Whole)),
        };
        let mut over = vec![pic.anchor(0.5, 0.5)];
        match i.sign {
            Some(Sign::Lock) => over.push(sign(Sign::Lock, 30.0 * z).anchor(0.5, 0.5)),
            Some(Sign::Check) => over.push(sign(Sign::Laurel, 40.0 * z).anchor(1.0, 0.0)),
            _ => {}
        }
        let words = vec![
            stack(over).wide().height(Len::Units(high * z)),
            label(&i.name).times(if long { 0.8 } else { 0.92 }).lines(2).centered().wide(),
            note(&i.note).times(SMALL * 0.94).lines(1).centered().wide(),
        ];
        b.put(board::acts(i, press(i.id, column(words).gap(z)).plate(Plate::Card)), x, y, w, h);
    };

    if let Some(Body::Pick(k)) = page.part("level") {
        // how strong the computer players are: once, for all of them
        b.ornament(space().look("sunk"), mid - 220.0, 107.0, 420.0, 42.0);
        b.put(fitting(&k.name, 136.0, z, theme), mid - 208.0, 114.0, 138.0, 28.0);
        for (n, name) in k.names.iter().enumerate().take(2) {
            let on = n == k.at;
            let arms = picture(id(["iv.level.easy", "iv.level.normal"][n]), 28.0 * z, 22.0 * z).fitted(Fit::Whole);
            let what = row(vec![arms, fitting(name, 74.0, z, theme).wide()]).gap(2.0 * z);
            let node = press(k.id.at(n), what).picks(k.id, n, false).look(if on { "act-on" } else { "act" });
            b.put(node, mid - 66.0 + n as f32 * 130.0, 112.0, 126.0, 32.0);
        }
        let (w, first) = (206.0_f32.min((b.w - 120.0) / 3.0 - 14.0), count.min(3));
        for (n, i) in all.items.iter().enumerate() {
            let (line, at, of) = if n < first { (0, n, first) } else { (1, n - first, count - first) };
            let x = mid - of as f32 * (w + 14.0) / 2.0 + at as f32 * (w + 14.0) + 7.0;
            card(b, i, x, 156.0 + line as f32 * 176.0, w, 170.0);
        }
        return true;
    }

    // the campaigns of one of them, and the boy who shows them
    let per = if count > 4 { 3 } else { 2 };
    let (_, wide) = across(b);
    let w = 230.0_f32.min((wide - 200.0) / per as f32 - 10.0);
    let left = if b.w > 1000.0 { 280.0 } else { 262.0 };
    stand(b, "iv.boy");
    let from = (mid + 60.0 - per as f32 * (w + 12.0) / 2.0).max(left);
    let lines = count.div_ceil(per);
    let h = 176.0_f32.min((484.0 - 116.0 + 10.0) / lines as f32 - 10.0);
    for (n, i) in all.items.iter().enumerate() {
        card(b, i, from + (n % per) as f32 * (w + 12.0), 116.0 + (n / per) as f32 * (h + 10.0), w, h);
    }
    true
}

/// The missions of a campaign one below the other, with whoever tells of them beside them; what each is about stands on its
/// own page. A lesson begins right here: the boy says what is learnt.
fn missions(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    let Some(Body::Items(all)) = page.part("main") else { return false };
    let count = all.items.len();
    if !has_room(b, room, 26.0) || count == 0 || count > 14 {
        return false;
    }
    let z = b.z;
    let lesson = board::main_act(page).filter(|i| i.id == id("play"));
    let teller = TELLERS.iter().find(|t| page.aside.iter().any(|i| i.id == id(&format!("teller:s4:{}", t.0))));
    let left = match (lesson, teller, page.about.as_ref().and_then(|a| a.pic)) {
        (Some(_), ..) => {
            stand(b, "iv.boy-shows");
            540.0
        }
        (_, Some(t), Some(p)) => {
            let (x, y, w, h) = (TELLER.0 as f32, TELLER.1 as f32, t.3 as f32 - TELLER.0 as f32, TELLER.2 as f32);
            b.ornament(picture(p, 1.0, 1.0).fitted(Fit::Whole), x, y, w, h);
            t.3 as f32 + 10.0
        }
        (_, None, Some(p)) => {
            // (nobody tells of this one: its picture in a frame)
            let w = (b.w * 0.36).min(360.0);
            b.ornament(space().look("sunk"), 90.0, 150.0, w, w * 0.6);
            b.ornament(picture(p, 1.0, 1.0).fitted(Fit::Whole), 96.0, 156.0, w - 12.0, w * 0.6 - 12.0);
            100.0 + w
        }
        _ => 90.0,
    };
    let free = b.w - 90.0 - left;
    let w = 320.0_f32.min(free - 12.0);
    let x = left + (free - w) / 2.0;
    let gap = 42.0_f32.min(372.0 / count as f32);
    let h = 31.0_f32.min(gap - 2.0);
    let next = all.items.iter().position(|i| i.sign != Some(Sign::Check) && !i.locked);
    for (n, i) in all.items.iter().enumerate() {
        let now = if lesson.is_some() { all.chosen == Some(n) } else { next == Some(n) };
        let number = if i.badge.is_empty() { (n + 1).to_string() } else { i.badge.to_string() };
        // (the lessons say their number themselves)
        let name = i.name.split_once(" · ").filter(|_| lesson.is_some()).map_or(&*i.name, |x| x.1);
        let mut what = vec![
            label(&format!("{number}.")).times(SMALL).lines(1).width(Len::Units(28.0 * z)),
            fitting(name, w - 110.0, z, theme).wide(),
        ];
        // (what nobody has won their way to yet is dark, as in the game; a press still asks)
        let later = i.sign == Some(Sign::Lock) || i.locked;
        if later {
            what = what.into_iter().map(|n| n.tone(Tone::Is([150, 146, 118, 255]))).collect();
        }
        if i.sign == Some(Sign::Check) {
            what.push(sign(Sign::Check, 20.0 * z));
        }
        let node = press(i.id, row(what).gap(0.0).pad(0.0, 0.0)).look(if now { "act-on" } else { "act" });
        b.put(board::acts(i, node), x, 116.0 + n as f32 * gap, w, h);
    }
    if let (Some(go), Some(Body::Story { text, .. })) = (lesson, page.part("story")) {
        let (left, wide) = (290.0, (x - 300.0).clamp(208.0, 330.0));
        b.ornament(space().look("sunk"), left, 316.0, wide, 190.0);
        b.put(scroll(page.id.at(1), rich(text).times(SMALL)).steady(), left + 12.0, 324.0, wide - 20.0, 134.0);
        gold(b, go, left + wide / 2.0 - 82.0, 466.0, 164.0, 30.0, theme);
    }
    true
}

/// Before a mission, over the whole width: its name and task, all that happened so far, its land and the tips.
fn briefing(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    let story = |slot: &str| if let Some(Body::Story { title, text, .. }) = page.part(slot) { Some((title, text)) } else { None };
    let (Some((name, task)), Some((_, tale))) = (story("task"), story("story")) else { return false };
    if !has_room(b, room, 26.0) {
        return false;
    }
    let z = b.z;
    let (x, w) = across(b);
    b.ornament(space().look("sunk"), x, 114.0, w, 62.0);
    b.put(fitting(name, w - 32.0, z * 0.86, theme).tone(Tone::Accent), x + 16.0, 118.0, w - 32.0, 26.0);
    b.put(note(task).lines(2).brief(), x + 16.0, 144.0, w - 32.0, 30.0);

    b.ornament(space().look("sunk"), x, 182.0, w, 196.0);
    let mut right = x + w - 14.0;
    if let Some(Body::Pick(k)) = page.part("preset") {
        right -= 144.0;
        opener(b, (k.id, &k.name, k.names.get(k.at).map_or("", |n| &**n), &k.help, false), right, 332.0, 144.0, theme);
        right -= 12.0;
    }
    let more: Vec<&Item> = if let Some(Body::Items(l)) = page.part("more") { l.items.iter().collect() } else { Vec::new() };
    // (with many buttons the words end a little higher)
    let above = 29.0 * (lines_of(&more, right - x - 12.0, z, theme) - 1) as f32;
    buttons_from(b, &more, (x + 12.0, 346.0 - above), right - x - 12.0, theme);
    b.put(scroll(page.id.at(1), rich(tale).times(0.9)).steady(), x + 14.0, 190.0, w - 24.0, 140.0 - above);

    let (land, y) = (240.0_f32, 386.0);
    let high = (land / LAND).round();
    if let Some(Body::Own(f)) = page.part("main") {
        b.put(f(&Room { w: land * z, h: high * z, ..*room }), x, y + 4.0, land, high);
    }
    let wide = b.w - PLATE.0 - 12.0 - x - 250.0;
    if let Some((head, tips)) = story("tips").filter(|_| wide > 120.0) {
        b.ornament(space().look("sunk"), x + 250.0, y, wide, 150.0);
        b.put(fitting(head, wide - 28.0, z, theme).tone(BLUE), x + 264.0, y + 7.0, wide - 28.0, 18.0);
        b.put(scroll(page.id.at(2), rich(tips).times(SMALL)).steady(), x + 264.0, y + 27.0, wide - 24.0, 114.0);
    }
    true
}

/// What was saved: the maps at the left, what there is of the chosen one beside them, and below both its land and all about it.
fn saved(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    let Some(Body::Pick(tabs)) = page.part("tabs") else { return false };
    if !has_room(b, room, 25.0) {
        return false;
    }
    let z = b.z;
    let (x, w) = across(b);
    tabs_row(b, tabs, x, 112.0, w, theme);
    let items = |slot: &str| if let Some(Body::Items(l)) = page.part(slot) { Some(l) } else { None };
    let maps = items("folders");
    let l = if maps.is_some() { 240.0_f32.min(w * 0.34) } else { -10.0 };
    let (r, wide) = (x + l + 10.0, w - l - 10.0);
    b.ornament(space().look("sunk"), r, 146.0, wide, 238.0);
    if let Some(list) = maps {
        b.ornament(space().look("sunk"), x, 146.0, l, 238.0);
        let (all, chosen, inner) = (list.items.clone(), list.chosen, l);
        let mut lines = rows(list.id, all.len(), 42.0 * z, move |n| {
            let (i, on) = (&all[n], chosen == Some(n));
            let name = label(&shortened(&i.name, inner - 80.0)).times(SMALL).lines(1).tone(if on { Tone::Accent } else { Tone::Ink });
            let words = column(vec![name, note(&i.note).times(0.8).lines(1).brief()]).gap(0.0).wide();
            let what = row(vec![picture(id("iv.folder"), 34.0 * z, 28.0 * z), words]).gap(8.0 * z);
            board::acts(i, press(i.id, what).look(if on { "line" } else { "folder" })).chosen(on)
        })
        .gap(4.0 * z);
        if let Kind::Rows(r) = &mut lines.kind {
            (r.ids, r.chosen, r.steady, r.dense) = (list.items.iter().map(|i| i.id).collect(), list.chosen, true, true);
        }
        b.put(lines, x + 6.0, 152.0, l - 10.0, 226.0);
    }
    let story = if let Some(Body::Story { title, text, pic }) = page.part("story") { Some((title, text, *pic)) } else { None };
    let search = if let Some(Body::Search { id, text, hint }) = page.part("search") { Some((*id, text, hint)) } else { None };
    match items("list") {
        Some(list) => {
            let (all, chosen) = (list.items.clone(), list.chosen);
            let cells = all.iter().any(|i| i.cells.len() == 2);
            let mut lines = rows(list.id, all.len(), 25.0 * z, move |n| {
                let i = &all[n];
                let mut what = Vec::new();
                if let Some(s) = i.sign {
                    what.push(row(vec![sign(s, 15.0 * z)]).width(Len::Units(20.0 * z)));
                }
                what.push(label(&i.name).times(SMALL).lines(1).brief().wide());
                if cells {
                    let cell = |n: usize, w: f32| row(vec![label(i.cells.get(n).map_or("", |c| &**c)).times(SMALL * 0.94).lines(1).centered().wide()]).width(Len::Units(w * z));
                    what.extend([cell(0, 60.0), cell(1, 124.0)]);
                } else {
                    what.push(note(&i.note).times(SMALL * 0.94).lines(1).brief().right().width(Len::Part(0.5)));
                }
                what.push(space().width(Len::Units(6.0 * z)));
                board::acts(i, press(i.id, row(what).gap(0.0)).look("line")).chosen(chosen == Some(n))
            })
            .gap(z);
            if let Kind::Rows(r) = &mut lines.kind {
                (r.ids, r.chosen, r.steady, r.dense) = (list.items.iter().map(|i| i.id).collect(), list.chosen, true, true);
            }
            b.put(lines, r + 8.0, 154.0, wide - 12.0, 7.0 * 26.0);
        }
        None => {
            if let Some((title, text, _)) = story {
                b.put(column(vec![label(title).tone(Tone::Accent).lines(2), rich(text).times(SMALL)]).gap(6.0), r + 14.0, 156.0, wide - 28.0, 170.0);
            }
        }
    }
    if let Some((at, text, hint)) = search {
        b.put(field(text, hint, 60).id(at).key(Action::Search).wide(), r + 8.0, 350.0, wide - 18.0, 26.0);
    }
    if let (Some((title, text, pic)), Some(_)) = (story, items("list")) {
        let (land, high) = (214.0, (214.0 / LAND).round());
        match pic {
            Some(p) => b.ornament(picture(p, 1.0, 1.0).fitted(Fit::Land), x + 1.0, 395.0, land - 2.0, high - 2.0),
            _ => b.piece(COVERED, x + 1.0, 395.0, land - 2.0, high - 2.0),
        }
        b.piece("iv.slant", x, 394.0, land, high);
        let (at, w) = (x + 224.0, b.w - PLATE.0 - 12.0 - x - 224.0);
        b.ornament(space().look("sunk"), at, 394.0, w, 142.0);
        let acts: Vec<&Item> = items("act").into_iter().flat_map(|l| l.items.iter().skip(1)).collect();
        let below = 29.0 * (lines_of(&acts, w - 24.0, z, theme) - 1) as f32;
        b.put(fitting(title, w - 28.0, z * 0.9, theme).brief().tone(Tone::Accent), at + 14.0, 400.0, w - 28.0, 22.0);
        b.put(scroll(page.id.at(1), rich(text).times(SMALL)).steady(), at + 14.0, 423.0, w - 24.0, if acts.is_empty() { 104.0 } else { 76.0 - below });
        buttons_from(b, &acts, (at + 12.0, 503.0 - below), w - 24.0, theme);
    }
    true
}

/// The matches of others: whoever plays and the way in by a code above them, and below them the one that is chosen, with its land.
fn meeting(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    let (Some(Body::Pick(tabs)), Some(Body::Items(me))) = (page.part("tabs"), page.part("account")) else { return false };
    if !has_room(b, room, 25.0) || page.part("host").is_none() {
        return false;
    }
    let z = b.z;
    let (x, w) = across(b);
    let items = |slot: &str| if let Some(Body::Items(l)) = page.part(slot) { Some(l) } else { None };
    let (mine, make) = (176.0_f32.min(w * 0.24), 162.0_f32.min(w * 0.23));
    let join = 110.0_f32.min(w * 0.16);
    if let Some(i) = me.items.first() {
        let what = row(vec![picture(id("iv.whose.1"), 22.0 * z, 22.0 * z), fitting(&i.name, mine - 56.0, z, theme).wide()]).gap(6.0 * z);
        b.put(board::acts(i, press(i.id, what).look("act")), x, 112.0, mine, 30.0);
    }
    if let Some(Body::Search { id, text, hint }) = page.part("code") {
        b.put(field(text, hint, 60).id(*id).wide(), x + mine + 12.0, 114.0, w - mine - make - join - 30.0, 27.0);
    }
    if let Some(i) = items("join").and_then(|l| l.items.first()) {
        gold(b, i, x + w - make - join - 8.0, 112.0, join, 30.0, theme);
    }
    if let Some(i) = items("host").and_then(|l| l.items.first()) {
        gold(b, i, x + w - make, 112.0, make, 30.0, theme);
    }
    let known = if let Some(Body::Options(o)) = page.part("known") { o.first() } else { None };
    let aside = if known.is_some() { 140.0 } else { 0.0 };
    tabs_row(b, tabs, x, 150.0, w - aside, theme);
    if let Some((e, Value::Switch(on))) = known.map(|e| (e, &e.value)) {
        b.put(ticked(e, *on, 126.0, z, theme), x + w - 132.0, 151.0, 132.0, 26.0);
    }

    b.ornament(space().look("sunk"), x, 182.0, w, 204.0);
    let story = if let Some(Body::Story { title, text, pic }) = page.part("story") { Some((title, text, *pic)) } else { None };
    let more: Vec<&Item> = items("more").into_iter().flat_map(|l| l.items.iter()).collect();
    let Some(list) = items("list") else {
        // (nobody plays: why, and what one can do)
        if let Some((title, text, _)) = story {
            b.put(column(vec![label(title).tone(Tone::Accent).centered().wide(), rich(text).times(SMALL).centered().wide()]).gap(8.0), x + w * 0.15, 240.0, w * 0.7, 110.0);
        }
        buttons_from(b, &more, (x, 398.0), b.w - PLATE.0 - 8.0 - x, theme);
        return true;
    };
    let (all, chosen) = (list.items.clone(), list.chosen);
    let cell = [(0, w * 0.24), (1, 56.0), (2, w * 0.24)];
    let mut lines = rows(list.id, all.len(), 25.0 * z, move |n| {
        let i = &all[n];
        let mut what = vec![label(&i.name).times(SMALL).lines(1).brief().wide()];
        for (n, wide) in cell {
            let text = label(i.cells.get(n).map_or("", |c| &**c)).times(SMALL * 0.94).lines(1).brief();
            what.push(row(vec![if n == 1 { text.centered().wide() } else { text.wide() }]).width(Len::Units(wide * z)));
        }
        what.push(row(vec![i.sign.map_or_else(space, |s| sign(s, 15.0 * z))]).width(Len::Units(24.0 * z)));
        board::acts(i, press(i.id, row(what).gap(0.0)).look("line")).chosen(chosen == Some(n))
    })
    .gap(z);
    if let Kind::Rows(r) = &mut lines.kind {
        (r.ids, r.chosen, r.steady, r.dense) = (list.items.iter().map(|i| i.id).collect(), list.chosen, true, true);
    }
    b.put(lines, x + 8.0, 190.0, w - 12.0, 7.0 * 26.0);
    if let Some((title, text, pic)) = story {
        let (land, high) = (240.0, (240.0 / LAND).round());
        match pic {
            Some(p) => b.ornament(picture(p, 1.0, 1.0).fitted(Fit::Land), x + 1.0, 397.0, land - 2.0, high - 2.0),
            _ => b.piece(COVERED, x + 1.0, 397.0, land - 2.0, high - 2.0),
        }
        b.piece("iv.slant", x, 396.0, land, high);
        let (at, w) = (x + 250.0, b.w - PLATE.0 - 12.0 - x - 250.0);
        b.ornament(space().look("sunk"), at, 396.0, w, 140.0);
        b.put(fitting(title, w - 28.0, z * 0.9, theme).tone(Tone::Accent), at + 14.0, 402.0, w - 28.0, 22.0);
        b.put(scroll(page.id.at(1), rich(text).times(SMALL)).steady(), at + 14.0, 425.0, w - 24.0, 72.0);
        // (the first thing that can be done is the stone on the plate, too; here it has its word)
        let act: Vec<&Item> = items("act").into_iter().flat_map(|l| l.items.iter().skip(1)).chain(more).collect();
        buttons_from(b, &act, (at + 12.0, 503.0), w - 24.0, theme);
    }
    true
}

/// Who has an account here: the profiles on this device, what is kept of them, and the way to another device, each in a field.
fn account(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    let Some(Body::Options(all)) = page.part("main") else { return false };
    if !has_room(b, room, 28.0) || page.aside.len() < 3 {
        return false;
    }
    let z = b.z;
    let (x, w) = across(b);
    let half = w / 2.0 - 5.0;
    let find = |names: &[&str]| all.iter().filter(|e| names.iter().any(|n| e.id == id(n))).collect::<Vec<_>>();
    let here = all.iter().filter(|e| matches!(e.value, Value::Head | Value::Choice { .. }) || e.id == id("name-first")).collect::<Vec<_>>();
    let files = find(&["keep-saves", "zip-saves", "keep-progress", "take-progress", "forget-saves"]);
    let away = find(&["show-code", "enter-code", "account-other"]);
    for (head, lines, x, y, w, h) in [(0, here, x, FROM, half, 200.0), (1, files, x + half + 10.0, FROM, half, 200.0), (2, away, x, 326.0, w, 122.0)] {
        b.ornament(space().look("sunk"), x, y, w, h);
        b.put(fitting(&page.aside[head].name, w - 28.0, z, theme).tone(BLUE), x + 14.0, y + 6.0, w - 28.0, 20.0);
        if lines.is_empty() {
            b.put(note(&page.aside[head].help).times(SMALL).lines(4), x + 14.0, y + 32.0, w - 28.0, 60.0);
            continue;
        }
        let each = if head == 2 { (w - 30.0) / lines.len() as f32 } else { w };
        let lines: Vec<Node> = lines
            .into_iter()
            .map(|e| match &e.value {
                // (whose profile it is)
                Value::Head => row(vec![fitting(&e.name, w - 60.0, z, theme).tone(Tone::Accent).wide()]).look("line").height(Len::Units(26.0 * z)),
                Value::Press(_) => {
                    let what = row(vec![fitting(&e.name, each - 50.0, z, theme).brief().centered().wide()]);
                    press(e.id, what).look("act").off(e.off).help(&e.help).height(Len::Units(28.0 * z))
                }
                _ => asked(e, w - 40.0, z, theme),
            })
            .collect();
        // (what leads to another device stands side by side)
        let all = if head == 2 { row(lines.into_iter().map(Node::wide).collect()).gap(8.0 * z) } else { column(lines).gap(5.0 * z) };
        b.put(scroll(page.id.at(head + 1), all), x + 12.0, y + 32.0, w - 22.0, h - 42.0);
    }
    true
}

/// Everything that explains the game: the boy, and a button for each.
fn support(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    let Some(Body::Items(all)) = page.part("main") else { return false };
    if !has_room(b, room, 30.0) || all.items.len() > 16 {
        return false;
    }
    stand(b, "iv.boy");
    // (as many as in one column of the game's own size, the others in a second one)
    let columns = if all.items.len() > 8 { 2 } else { 1 };
    let lines = all.items.len().div_ceil(columns);
    let free = b.w - 90.0 - 280.0;
    let w = 220.0_f32.min((free - 16.0) / columns as f32);
    let x = if columns == 1 { b.w / 2.0 - 20.0 } else { 280.0 + (free - 2.0 * w - 16.0) / 2.0 };
    for (n, i) in all.items.iter().enumerate() {
        gold(b, i, x + (n / lines) as f32 * (w + 16.0), 128.0 + (n % lines) as f32 * 46.0, w, 30.0, theme);
    }
    if page.part("help").is_some() {
        b.put(explain(2), 280.0, 500.0, b.w - PLATE.0 - 290.0, 36.0);
    }
    true
}

/// A tick and its word, as the game has them for what is on or off.
fn ticked(e: &Entry, on: bool, wide: f32, z: f32, theme: &Theme) -> Node {
    let mut n = row(vec![switch(on).id(e.id), fitting(&e.name, wide - 30.0, z, theme).wide()]).gap(8.0 * z).off(e.off).help(&e.help);
    n.holds = true;
    n.kids[0].h = Len::Units(24.0 * z);
    n
}

/// A line of the settings as the game has them: a tick for on and off, a red stone for one of a few that are all in sight, and
/// arrows only where there are many.
fn asked(e: &Entry, wide: f32, z: f32, theme: &Theme) -> Node {
    let plain = e.undo.is_none() && e.mark.is_none() && e.folds.is_none();
    let name = |w: f32| {
        let mut all = vec![label(&e.name).times(0.92).lines(2).wide()];
        if e.changed {
            all.push(sign(Sign::Star, 13.0 * z).tone(Tone::Accent));
        }
        row(all).gap(4.0 * z).width(Len::Units(w * z))
    };
    let first = (wide * 0.36).min(240.0);
    let rest = wide - first - 14.0;
    let few = |names: &[std::rc::Rc<str>]| names.len() <= 3 && names.iter().all(|n| board::wide(n.trim_end(), Role::Label, theme) * SMALL / z + 30.0 <= rest / names.len() as f32);
    let line = match &e.value {
        Value::Head if e.mark.is_some() => return wusel_ui::skin::entry_alone(e).height(Len::Units(20.0 * z)),
        Value::Head => return label(&e.name).tone(BLUE).lines(1),
        Value::Switch(on) if plain => {
            let mut n = row(vec![switch(*on).id(e.id), label(&e.name).times(0.92).lines(2).wide()]).gap(8.0 * z);
            if e.changed {
                n.kids.push(sign(Sign::Star, 13.0 * z).tone(Tone::Accent));
            }
            n.holds = true;
            n.kids[0].h = Len::Units(28.0 * z);
            n
        }
        Value::Choice { names, at } | Value::Few { names, at } if plain && few(names) => {
            let one = |(n, name): (usize, &std::rc::Rc<str>)| {
                let on = n == *at;
                let stone = picture(id(if on { "iv.dot-on" } else { "iv.dot" }), 20.0 * z, 20.0 * z);
                let word = label(name.trim_end()).times(SMALL).lines(1).tone(if on { Tone::Accent } else { Tone::Ink }).wide();
                press(e.id.at(n), row(vec![stone, word]).gap(6.0 * z)).picks(e.id, n, false).look("stone").off(e.off).width(Len::Fill(1.0)).height(Len::Units(26.0 * z))
            };
            row(vec![name(first), row(names.iter().enumerate().map(one).collect()).gap(4.0 * z).wide()]).gap(8.0 * z)
        }
        Value::Press(says) if plain => {
            // (what opens something is a button with its word, at the right)
            let word = if says.is_empty() { "…" } else { says };
            let w = (board::wide(word, Role::Label, theme) * SMALL / z + 34.0).clamp(90.0, wide * 0.5);
            let go = press(e.id, row(vec![fitting(word, w - 22.0, z, theme).centered().wide()])).look("act").off(e.off).width(Len::Units(w * z)).height(Len::Units(26.0 * z));
            row(vec![label(&e.name).times(0.92).lines(2).wide(), go]).gap(8.0 * z)
        }
        _ => {
            let mut n = wusel_ui::skin::entry_alone(e).look("bare");
            let sets = |k: &Node| matches!(k.kind, Kind::Choice { .. } | Kind::Slider { .. } | Kind::Field { .. });
            if wide < 480.0 && n.kids.last().is_some_and(sets) {
                // (what is set goes below its name there)
                let mut set = n.kids.pop().unwrap_or_else(space);
                (set.w, set.h, set.least_w) = (Len::Fill(1.0), Len::Units(28.0 * z), 0.0);
                return column(vec![label(&e.name).times(0.92).lines(2), set]).gap(0.0).wide().help(&e.help);
            }
            if let Some(last) = n.kids.last_mut().filter(|k| sets(k) || matches!(k.kind, Kind::Switch { .. } | Kind::Keys { .. })) {
                last.h = Len::Units(28.0 * z);
            }
            n
        }
    };
    // (a long name takes two lines)
    let long = board::wide(&e.name, Role::Label, theme) * 0.92 / z > wide - 50.0;
    let line = line.off(e.off).help(&e.help).height(Len::Units(if long { 44.0 } else { 32.0 } * z));
    // (what was looked for says where it has its place)
    let below = [&*e.place, &*e.note].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
    if below.is_empty() { line } else { column(vec![line, note(&below).times(SMALL).lines(9)]).gap(0.0).wide() }
}

/// These lines one below the other, with a cut between them.
fn settings_of(all: &[Entry], wide: f32, z: f32, theme: &Theme) -> Node {
    let mut out: Vec<Node> = Vec::new();
    for (n, e) in all.iter().enumerate() {
        let head = matches!(e.value, Value::Head);
        if n > 0 && !head && !matches!(all[n - 1].value, Value::Head) {
            out.push(space().look("cut").wide().height(Len::Units(z.max(1.0))));
        }
        out.push(asked(e, wide, z, theme));
    }
    column(out).gap(3.0 * z).wide()
}

/// Whoever plays: who they are, what they played last and achieved; and beside it their friends.
fn profile(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    let Some(Body::Story { title, text, .. }) = page.part("story") else { return false };
    if !Places::fits(b, room, 26.0) || b.h > 640.0 {
        return false;
    }
    let z = b.z;
    let across = (b.w - 150.0).min(880.0);
    let x = (b.w - across) / 2.0;
    let items = |slot: &str| if let Some(Body::Items(l)) = page.part(slot) { Some(l) } else { None };
    let beside = items("friends");
    let right = if beside.is_some() { (across * 0.4).min(330.0) } else { 0.0 };
    let l = across - right - if right > 0.0 { 10.0 } else { 0.0 };
    let heading = |b: &mut Ground, name: &str, x: f32, y: f32, w: f32| b.put(fitting(name, w, z, theme).tone(BLUE), x + 14.0, y + 6.0, w - 28.0, 18.0);

    // who it is: the head of the game's settler, the name, and how far they have come
    b.ornament(space().look("sunk"), x, 104.0, l, 70.0);
    b.piece("iv.whose.1", x + 12.0, 118.0, 42.0, 42.0);
    b.put(label(title).times(1.25).tone(Tone::Accent).lines(1).brief(), x + 66.0, 108.0, l - 80.0, 26.0);
    b.put(note(text).times(SMALL).lines(2), x + 66.0, 134.0, l - 80.0, 37.0);

    let honours = items("honours");
    let end = if honours.is_some() { 398.0 } else { 484.0 };
    b.ornament(space().look("sunk"), x, 178.0, l, end - 178.0);
    let named = |slot: &str| page.aside.iter().find(|i| i.id == id(slot)).map_or("", |i| &*i.name);
    heading(b, named("profile-last"), x, 178.0, l);
    match items("list") {
        Some(list) => b.put(dense(list, l - 28.0, z, theme), x + 8.0, 204.0, l - 12.0, ((end - 212.0) / 26.0).floor() * 26.0),
        None => b.put(note(page.aside.iter().find(|i| i.id == id("profile-last")).map_or("", |i| &*i.help)).times(SMALL).lines(3), x + 14.0, 206.0, l - 28.0, 60.0),
    }
    if let Some(list) = honours {
        let count = list.items.len().min(3);
        let w = (l - 8.0 * (count - 1) as f32) / count as f32;
        for (n, i) in list.items.iter().take(count).enumerate() {
            // (where it is narrow the name stands below its picture)
            let side = if w < 170.0 { 32.0 } else { 40.0 };
            let pic = i.pic.map_or_else(|| sign(Sign::Laurel, side * z), |p| picture(p, side * z, side * z).fitted(Fit::Whole));
            let name = label(&i.name).times(if w < 170.0 { 0.78 } else { SMALL });
            let what = match w < 170.0 {
                true => column(vec![pic.own(Align::Center), name.lines(1).brief().centered().wide()]).gap(2.0 * z),
                false => row(vec![pic, name.lines(2).wide()]).gap(6.0 * z),
            };
            b.put(board::acts(i, press(i.id, what).plate(Plate::Card)).help(&i.note), x + (w + 8.0) * n as f32, 406.0, w, 78.0);
        }
    }

    // the friends: those who are there first
    if let Some(list) = beside {
        let at = x + l + 10.0;
        b.ornament(space().look("sunk"), at, 108.0, right, 376.0);
        heading(b, named("friends"), at, 108.0, right);
        if list.items.is_empty() {
            let help = page.aside.iter().find(|i| i.id == id("friends")).map_or("", |i| &*i.help);
            b.put(note(help).times(SMALL).lines(8), at + 14.0, 136.0, right - 28.0, 120.0);
        } else {
            b.put(dense(list, right - 28.0, z, theme), at + 8.0, 134.0, right - 12.0, 11.0 * 26.0);
        }
        if let Some(Body::Search { id, text, hint }) = page.part("code") {
            b.put(field(text, hint, 60).id(*id).wide(), at + 10.0, 446.0, right - 20.0, 28.0);
        }
    }
    let buttons: Vec<&Item> = items("more").into_iter().flat_map(|l| l.items.iter()).collect();
    buttons_from(b, &buttons, (x, 490.0), b.w - PLATE.0 - 8.0 - x, theme);
    true
}

/// The blue of the game's headings.
const BLUE: Tone = Tone::Is([0x78, 0xc0, 0xe0, 255]);

/// The page of the maps, and the one that loads others: the list in a sunken field, close lines with a small picture of the land; the land of the chosen one
/// in a slanted frame, above it what is said about it; and at the right the game's signs for the kinds of maps. `false`: this
/// screen has no room for it.
fn maps(page: &Page, room: &Room, b: &mut Ground, theme: &Theme) -> bool {
    const TOP: f32 = FROM;
    /// A row, and with the gap below it.
    const ROW: (f32, f32) = (25.0, 26.0);
    let Some(Body::Story { title, text, pic }) = page.part("story") else { return false };
    let list = if let Some(Body::Items(l)) = page.part("list") { Some(l) } else { None };
    let web = &*page.kind == "library";
    let z = b.z;
    if !Places::fits(b, room, ROW.0) || list.is_some_and(|l| l.titles.len() != 3) {
        return false;
    }
    let small = |s: &str| label(s).times(SMALL).lines(1);
    let p = Places::of(b);
    let (x, l, info) = (p.x, p.left, p.info);
    // (near the smallest letters there are "768×384" needs more)
    let sizes = (board::wide("768×384", Role::Label, theme) * SMALL / z + 6.0).clamp(54.0, 74.0);
    let narrow = l < 400.0;

    // whose maps, and the search
    b.ornament(space().look("sunk"), x, TOP, l, HIGH);
    let widest = page.part("filter").map_or("", |f| if let Body::Pick(k) = f { k.names.get(k.at).map_or("", |n| &**n) } else { "" });
    let whose = (board::wide(widest, Role::Label, theme) * SMALL / z + 44.0).clamp(if narrow { 126.0 } else { 134.0 }, l * 0.5);
    let mut free = (x + 10.0, l - 20.0);
    if let (Some(Body::Pick(k)), false) = (page.part("filter"), web) {
        // (four signs close beside each other, the same as at the end of the lines: a press shows only those, another one all again)
        for (n, name) in k.names.iter().enumerate().skip(1) {
            let sign = id(&format!("iv.whose.{n}"));
            let i = picture(sign, 22.0 * z, 22.0 * z).stages(&format!("iv.whose.{n}-lit"), "", "");
            let at = x + l - 114.0 + (n - 1) as f32 * 26.0;
            if k.at == n {
                b.piece("iv.ring", at - 2.0, TOP + 8.0, 29.0, 29.0);
            }
            b.put(press(k.id.at(n), stack(vec![i.anchor(0.5, 0.5)]).fill()).picks(k.id, n, true).look("stone").help(name), at, TOP + 10.0, 25.0, 26.0);
        }
        free.1 = l - 132.0;
    } else if let Some(Body::Pick(k)) = page.part("filter") {
        free = (x + whose + 18.0, l - whose - 28.0);
        let now = k.names.get(k.at).map_or("", |n| &**n);
        let n = press(k.id, row(vec![fitting(now, whose - 44.0, z, theme).wide(), sign(Sign::Down, 14.0 * z)]).gap(2.0 * z)).plate(Plate::Field).help(&k.help);
        b.put(n, x + 10.0, TOP + 10.0, whose, 26.0);
    }
    if let Some(Body::Search { id, text, hint }) = page.part("search") {
        b.put(field(text, hint, 60).id(*id).key(Action::Search).wide(), free.0, TOP + 10.0, free.1, 26.0);
    }

    // the list
    // (the bar of a long list has its room behind them)
    let over = [(0, 10.0, l - 200.0), (2, l - 153.0 - sizes / 2.0, 66.0), (1, l - 121.0, 84.0)];
    for (h, at, wide, n) in list.into_iter().flat_map(|l| over.map(|(n, at, wide)| (&l.titles[n], at, wide, n))) {
        let name = fitting(&h.name, wide - if h.sorts { 22.0 } else { 8.0 }, z, theme).tone(BLUE).wide();
        let mut what = vec![if n == 0 { name.width(Len::Fit) } else { name.centered() }];
        if h.sorts {
            what.push(sign(if h.falls { Sign::Down } else { Sign::Up }, 9.0 * z));
        }
        b.put(press(h.id, row(what).gap(2.0 * z)).look("head"), x + at, TOP + 40.0, wide, 22.0);
    }
    let names = l - 154.0 - sizes;
    let made = move |list: &Items| {
    let (items, chosen) = (list.items.clone(), list.chosen);
    let mut all = rows(list.id, items.len(), ROW.0 * z, move |n| {
        let (i, on) = (&items[n], chosen == Some(n));
        let cell = |n: usize| i.cells.get(n).map_or("", |c| &**c);
        // (most maps are as wide as high: once is enough)
        let size = cell(1).split_once(" × ").filter(|s| s.0 == s.1).map_or_else(|| cell(1).replace(' ', ""), |s| s.0.into());
        let name = row(vec![small(&shortened(&i.name, names - if i.locked { 16.0 } else { 0.0 })).wide()].into_iter().chain(i.locked.then(|| sign(Sign::Lock, 16.0 * z))).collect());
        let land = i.pic.map_or_else(space, |p| picture(p, 28.0 * z, 16.0 * z).fitted(Fit::Land)).width(Len::Units(32.0 * z));
        let number = |s: &str, wide: f32| small(s).centered().width(Len::Units(wide * z));
        // (whose it is; or how far it is on its way here, and else how much there is to load)
        let state = match (i.progress, i.sign.filter(|_| web)) {
            (Some(p), _) => progress(p).wide(),
            (_, Some(s)) => sign(s, 16.0 * z).tone(if s == Sign::Check { Tone::Good } else { Tone::Accent }).anchor(0.5, 0.5),
            _ if !web => picture(id(&format!("iv.whose.{}", cell(2))), 19.0 * z, 19.0 * z).anchor(0.5, 0.5),
            _ => note(cell(2)).times(0.86).tone(Tone::Accent).lines(1).centered().wide(),
        };
        let what = vec![
            land,
            name.width(Len::Units(names * z)),
            number(&size, sizes),
            number(cell(0), 38.0),
            row(vec![state]).align(Align::Center, Align::Center).width(Len::Units(52.0 * z)),
        ];
        board::acts(i, press(i.id, row(what).gap(0.0)).look("line")).chosen(on)
    })
    .gap((ROW.1 - ROW.0) * z);
    if let Kind::Rows(r) = &mut all.kind {
        (r.ids, r.chosen, r.steady, r.dense) = (list.items.iter().map(|i| i.id).collect(), list.chosen, true, true);
    }
    all
    };
    if let Some(list) = list {
        b.put(made(list), x + 8.0, TOP + 64.0, l - 12.0, 10.0 * ROW.1);
    }
    {
        // (how many there are, and the way to more of them)
        let more = if let Some(Body::Items(more)) = page.part("more") { more.items.iter().find(|i| web || i.id == id("sources")) } else { None };
        let sign_wide = if web { 0.0 } else { 23.0 };
        let wide = more.map_or(0.0, |i| (board::wide(&i.name, Role::Label, theme) * SMALL / z + 22.0 + sign_wide).clamp(if narrow { 140.0 } else { 168.0 }, l * 0.6));
        b.put(note(&page.note).times(SMALL).lines(2), x + 14.0, TOP + 328.0, l - wide - 26.0, 34.0);
        if let Some(i) = more {
            let mut what = vec![fitting(&i.name, wide - 20.0 - sign_wide, z, theme).centered().wide()];
            if !web {
                what.insert(0, picture(id("iv.whose.4"), 19.0 * z, 19.0 * z));
            }
            b.put(board::acts(i, press(i.id, row(what).gap(4.0 * z)).look("act")), x + l - wide - 8.0, TOP + 329.0, wide, 30.0);
        }
    }

    // the land, and what is said about it
    // (the words above, beside the kinds of maps, and the land below both: in the same place on every page of the maps)
    let (at, from, (land, high)) = (p.at, TOP, p.land);
    let (left, top) = p.land(b, *pic);
    if let Some(i) = page.aside.iter().find(|i| i.id == id("behind:land")) {
        b.put(press(i.id, space()).look("stone").help(&i.name), left + land * 0.17, top, land * 0.66, high);
    }
    let (rest, broad) = (p.rest, info);
    b.ornament(space().look("sunk"), at, from, broad, rest);
    let more = page.part("act").and_then(|a| if let Body::Items(l) = a { l.items.get(1) } else { None });
    let all = page.aside.iter().find(|i| i.id == id("behind:story"));
    let foot = if more.is_some() || all.is_some() { 26.0 } else { 0.0 };
    // (first the facts, small; then what its maker tells, apart from them)
    let (facts, tale) = text.split_once("\n\n").unwrap_or((text, ""));
    let mut said = vec![label(title).lines(2).tone(Tone::Accent), note(facts).times(SMALL).lines(12)];
    if !tale.is_empty() {
        said.push(space().look("between").wide().height(Len::Units(z.max(1.0))));
        said.push(rich(tale.trim()).times(0.86));
    }
    let said = column(said).gap(5.0 * z);
    b.put(scroll(page.id.at(1), said).steady(), at + 13.0, from + 8.0, broad - 22.0, rest - 16.0 - foot);
    if let Some(i) = all {
        b.put(board::acts(i, press(i.id, row(vec![small(&i.name).wide()])).look("word")), at + 11.0, from + rest - 30.0, broad / 2.0 + 10.0, 24.0);
    }
    if let Some(i) = more {
        // (what is seldom done with a map)
        b.put(board::acts(i, press(i.id, row(vec![small(&i.name).right().wide()])).look("word")), at + broad / 2.0 + 24.0, from + rest - 30.0, broad / 2.0 - 34.0, 24.0);
    }

    p.kinds(b, page.part("tabs").and_then(|k| if let Body::Pick(k) = k { Some(k) } else { None }), web);
    true
}

/// The first page with all its entries in one column, as large as the game's own page: in groups from the top, and the
/// last of them right above the way out.
struct Entries<'a> {
    groups: Vec<Vec<&'a Item>>,
    last: Vec<&'a Item>,
    /// What is only being tried out: apart from the others, smaller, and red.
    trial: Option<&'a Item>,
    quit: Option<&'a Item>,
    switch: Option<&'a Item>,
    news: Option<&'a Item>,
    party: Option<&'a Party>,
    seen: Option<&'a Item>,
    foot: Vec<&'a Item>,
    /// Pixels of the original from the left, and how wide.
    x: f32,
    w: f32,
}

impl<'a> Entries<'a> {
    /// How high a button is, and how far the next one is below it.
    const HIGH: f32 = 33.0;
    const NEXT: f32 = 37.0;
    /// More of it between two groups.
    const GROUP: f32 = 8.0;
    /// The same where one more stands between them.
    const CLOSE: (f32, f32) = (34.5, 6.5);
    /// How much narrower at each side that one is.
    const IN: f32 = 14.0;
    const FROM: f32 = 129.0;
    const QUIT: f32 = 511.0;
    /// How large the stone beside the friends is.
    const STONE: f32 = 17.0;
    /// The words at the foot, of the size of those on buttons.
    const FOOT: f32 = 0.86;

    /// `None`: this page has other entries, or the screen no room for them in this size.
    fn of(page: &'a Page, room: &Room, b: &Ground, theme: &Theme) -> Option<Entries<'a>> {
        let s = Start::of(page);
        let all: Vec<&Item> = s.all.iter().chain(&s.small).chain(&s.last).copied().collect();
        let (seen, foot): (Vec<&Item>, Vec<&Item>) = page.aside.iter().partition(|i| i.id == id("seen-as"));
        let find = |name: &str| all.iter().copied().find(|i| i.id == id(name));
        let some = |names: &[&str]| names.iter().filter_map(|n| find(n)).collect::<Vec<_>>();
        let groups = [some(&["people"]), some(&["tutorial", "extras"]), some(&["campaigns", "maps", "online"])];
        let last = some(&["saves", "editor", "options"]);
        let (trial, quit) = (find("showcase"), find("quit"));
        let known = groups.iter().map(Vec::len).sum::<usize>() + last.len() + usize::from(trial.is_some()) + usize::from(quit.is_some());
        if known != all.len() || groups.iter().any(Vec::is_empty) {
            return None;
        }
        let narrow = b.w < 900.0;
        let w = if narrow { 164.0 } else { 210.0 };
        let x = if narrow { b.w - 240.0 } else { 640.0 + (b.w - 84.0 - 640.0 - w) / 2.0 };
        // (a long name of a player is cut off, it does not change the page)
        let widest = all.iter().filter(|i| i.id != id("people")).map(|i| board::wide(&i.name, Role::Label, theme)).fold(0.0, f32::max);
        let fits = !b.low && b.w >= 780.0 && Self::HIGH * b.z >= room.finger.max(44.0) && widest <= (w - 20.0) * b.z * 1.15;
        fits.then_some(Entries { groups: groups.into(), last, trial, quit, switch: s.switch, news: s.news, party: s.party, seen: seen.first().copied(), foot, x, w })
    }

    fn arrange(self, room: &Room, mut b: Ground, theme: &Theme, hd: bool) -> Node {
        let (x, w, z) = (self.x, self.w, b.z);
        let middle = x + w / 2.0;
        stand(&mut b, "iv.heroes");
        b.piece("iv.logo", middle - 83.0, 25.0, 166.0, 72.6);
        let word = |i: &Item, look: &str| board::acts(i, press(i.id, label(&i.name).role(Role::Note).lines(1).centered().wide()).look(look));
        if let Some(i) = self.switch {
            b.put(word(i, "word"), middle - w / 2.0, 99.0, w, 25.0);
        }
        let pad = theme.look(Plate::Row).pad_x;
        // at the foot, as heavy as the golden names between them
        let foot = |name: &str| label(name).times(Self::FOOT).lines(1);
        let foot_wide = |name: &str| board::wide(name, Role::Label, theme) * Self::FOOT / z + 12.0;
        let one = |b: &mut Ground, i: &Item, y: f32| {
            // (who plays is no way to play: the game's brown plate, on which it writes names)
            let me = i.id == id("people");
            let plate = if me { Plate::Row } else { Plate::Button };
            let what = if me && (!i.badge.is_empty() || self.seen.is_some()) {
                // how many friends are there, and behind it the stone; the name is in the middle where there is room for that
                let (number, stone) = (Len::Units(20.0 * z), Len::Units(((Self::STONE + 13.0) * z - pad).max(0.0)));
                let how_many = label(&i.badge).times(0.9).tone(Tone::Good).lines(1).right().width(number);
                match w > 200.0 {
                    true => vec![space().width(stone), space().width(number), label(&i.name).lines(1).centered().wide(), how_many, space().width(stone)],
                    false => vec![label(&i.name).lines(1).wide(), how_many, space().width(stone)],
                }
            } else {
                vec![label(&i.name).lines(1).centered().wide()]
            };
            b.put(board::acts(i, press(i.id, row(what).gap(0.0)).plate(plate)), x, y, w, Self::HIGH);
            if let Some(s) = self.seen.filter(|_| me) {
                let name = match s.sign {
                    Some(Sign::Moon) => "iv.seen.away",
                    Some(Sign::Eye) => "iv.seen.invisible",
                    _ => "iv.seen.online",
                };
                let stone = picture(id(name), Self::STONE * z, Self::STONE * z).stages(&format!("{name}-lit"), "", "");
                let n = press(s.id, stack(vec![stone.anchor(0.5, 0.5)]).fill()).look("stone");
                let side = Self::HIGH - 4.0;
                b.put(board::acts(s, n).help(&format!("{}: {}", s.name, s.help)), x + w - 20.0 - side / 2.0, y + 1.5, side, side);
            }
        };
        let (next, group_gap) = if self.trial.is_some() { Self::CLOSE } else { (Self::NEXT, Self::GROUP) };
        let mut y = Self::FROM;
        for group in &self.groups {
            for i in group {
                one(&mut b, i, y);
                y += next;
            }
            y += group_gap;
        }
        let below = if self.quit.is_some() { Self::QUIT - group_gap } else { Self::QUIT + next };
        for (n, i) in self.last.iter().rev().enumerate() {
            one(&mut b, i, below - (n + 1) as f32 * next);
        }
        if let Some(i) = self.trial {
            // (in the middle of what is left between the others)
            let (from, to) = (y - group_gap - next + Self::HIGH, below - self.last.len() as f32 * next);
            let sign = picture(id("iv.level.normal"), 28.0 * z, 21.0 * z);
            let what = row(vec![space().wide(), sign, label(&i.name).lines(1), space().wide()]).gap(8.0 * z);
            b.put(board::acts(i, press(i.id, what).look("trial")), x + Self::IN, (from + to - Self::HIGH) / 2.0, w - 2.0 * Self::IN, Self::HIGH);
        }
        if let Some(i) = self.quit {
            one(&mut b, i, Self::QUIT);
        }
        // on the rocks below the way out: which version this is, or that there is a new one. What nobody has read yet shines
        // (see [`alive`])
        let mut free = b.w - 88.0;
        if let Some(i) = self.news {
            let wide = foot_wide(&i.name).min(230.0);
            let left = (middle - wide / 2.0).min(b.w - 88.0 - wide);
            let new = i.rank == Rank::Main;
            if new {
                b.ornament(picture(id(GLOW), 1.0, 1.0), left - 14.0, 566.0, wide + 28.0, 37.0);
            }
            b.put(board::acts(i, press(i.id, foot(&i.name).centered().wide()).look(if new { "word-new" } else { "word" })), left, 572.0, wide, 25.0);
            free = left - 8.0;
        }
        // whose program this is, and whose pictures these are while they are used: each leads to its own page
        let find = |name: &str| self.foot.iter().copied().find(|i| i.id == id(name));
        let (name, by) = (112.0, 224.0);
        let theirs = find("hd-patch").filter(|_| hd);
        let all = 33.0 + name + if theirs.is_some() { by } else { 0.0 };
        let left = (b.w / 2.0 - all / 2.0).min(free - all).max(88.0);
        let gold = |b: &mut Ground, i: &Item, what: Vec<Node>, x: f32, wide: f32| {
            b.put(board::acts(i, press(i.id, row(what).gap(5.0 * z)).look("stone")), x, 570.0, wide, 28.0);
        };
        if let Some(i) = find("engine") {
            let ours = picture(id("iv.wusel"), name * z, name * z * NAME.1 as f32 / NAME.0 as f32);
            gold(&mut b, i, vec![picture(id("iv.icon"), 27.0 * z, 27.0 * z), ours], left, 33.0 + name);
        }
        if let Some(i) = theirs {
            let what = picture(id("iv.hd"), (by - 4.0) * z, (by - 4.0) * z * HD.1 as f32 / HD.0 as f32);
            gold(&mut b, i, vec![what], left + 33.0 + name + 2.0, by - 2.0);
        }
        if let Some(p) = self.party {
            let wide = (room.w * 0.45).clamp(300.0, 620.0);
            b.stage.put(column(vec![party::arrange(p, wide, 84.0, &Default::default())]).align(Align::Start, Align::End), (b.x + SIDE * z).max(0.0), (b.y + LOW * z).min(room.h) - 170.0, wide, 170.0);
        }
        b.stage.done()
    }
}

/// The heroes, the name of the game, and its buttons one below the other.
fn start(page: &Page, room: &Room, mut b: Ground, theme: &Theme, hd: bool) -> Node {
    if let Some(list) = Entries::of(page, room, &b, theme) {
        return list.arrange(room, b, theme, hd);
    }
    let z = b.z;
    let mut s = Start::of(page);
    let tidy = s.is_tidy();
    if tidy {
        (s.signs, s.pictures) = (true, &MARKS);
        s.size.1 = (36.0 * z).clamp(34.0, 66.0);
    }
    // (one alone beside many others is what the game did not have)
    let more = if s.small.len() == 1 && !tidy && s.all.len() > 4 { s.small.pop() } else { None };
    // the name of the game, larger where few entries stand below it; it is the way to another one
    // (a little smaller where the room is short: the plate that says so stands below it)
    let (logo, above) = match (tidy, b.low) {
        (true, true) => (0.73, 10.0),
        (true, false) => (1.35, 29.0),
        (false, true) => (0.9, 30.0),
        (false, false) => (1.0, 43.0),
    };
    let switch = if s.switch.is_some() { board::SWITCH_BELOW } else { 0.0 };
    let from = match () {
        _ if tidy || switch > 0.0 => b.y + (above + 66.0 * logo) * z + switch + 8.0 * z,
        _ if b.low => b.y + 104.0 * z,
        _ => b.y + 122.0 * z,
    };
    let to = (b.y + z * LOW).min(room.h);
    let right = (b.x + (b.w - 86.0) * z).min(room.w);
    let most = right - (b.x + SIDE * z).max(0.0);
    let gap = (5.0 * z).max(6.0);
    let least = (30.0 * z).max(room.finger).max(50.0);
    // a version that came while somebody was here has a button of its own below the others
    let update = s.news.filter(|i| i.rank == Rank::Main && tidy);
    let group = 14.0 * z;
    let update_gap = if b.low { gap } else { group };
    let more_room = if update.is_some() { update_gap } else { 0.0 };
    let each = |lines: usize, around: f32| (to - from - around - more_room) / (lines + usize::from(update.is_some())) as f32 - gap - 1.0;
    // all of them are buttons as in the game, or the seldom ones stand side by side where that is too much
    let one = each(s.all.len() + s.small.len() + s.last.len(), 3.0 * group);
    if tidy && one >= least {
        s.as_one_list();
    }
    let high = match tidy {
        // all of them with room between them, and none larger than it has to be
        true if s.small.is_empty() => one.min(least.max(51.0 * z)),
        true => each(s.all.len() + s.last.len(), s.small_high(0.0, theme) + group + 2.0 * gap + 4.0).clamp(least, least.max(51.0 * z)),
        false => least,
    };
    if tidy {
        s.size.0 = (high * 0.7).clamp(30.0, 66.0);
        s.letters = if high >= 80.0 { Role::Head } else { Role::Label };
    }
    let to = if update.is_some() { to - high - update_gap } else { to };
    // the heroes are there if nothing would lie over them (a little does in the game, too)
    let own = if tidy { (b.w - 86.0 - HEROES).clamp(161.0, 316.0) } else { 161.0 };
    let broad = s.broad((own * z).max(270.0), 1.0, theme).min(most);
    let dress = |i: &Item, n: Node| n.plate(if i.rank == Rank::Main { Plate::Main } else { Plate::Button });
    let (list, wide, needed) = s.entries(page.id.at(1), (broad, high), (gap, if tidy { group } else { 0.0 }), (most, to - from), theme, dress);
    let free = (right - wide - b.x) / z;
    if free > 520.0 {
        stand(&mut b, "iv.heroes");
    }
    let middle = (right - wide / 2.0 - b.x) / z;
    b.piece("iv.logo", middle - 75.5 * logo, above, 151.0 * logo, 66.0 * logo);
    if let Some(i) = s.switch {
        // (there is room at both sides of a small name for the word below it)
        let w = (151.0 * logo * z).max(board::switch_wide(i, theme)).min(wide);
        let name = (b.x + middle * z - w / 2.0, b.y + above * z, w, 66.0 * logo * z);
        b.stage.switch(i, Some(name), room, theme);
    }
    b.stage.put(list, right - wide, from, wide, needed);
    if let Some(i) = update {
        let word = label(&i.name).lines(1).centered().wide();
        // (where there is little room the word is what counts)
        let look = &theme.texts[Role::Label as usize];
        let needs = board::wide(&i.name, Role::Label, theme) * look.min / look.size + 30.0 + theme.gap + 2.0 * theme.look(Plate::Main).pad_x;
        let n = row(if needs <= wide { vec![sign(Sign::Star, 30.0), word] } else { vec![word] });
        b.stage.put(board::acts(i, press(i.id, n).plate(Plate::Main)), right - wide, from + needed + update_gap, wide, high);
    }

    // below the heroes: who is here, and what is new, as small as the game writes its version
    let mut below = Vec::new();
    let room_there = (free * z - SIDE * z - 40.0).clamp(300.0, 620.0);
    let party = s.party.is_some();
    if let Some(p) = s.party {
        below.push(party::arrange(p, room_there, 84.0, &Default::default()));
    }
    let mut news = s.news.filter(|_| update.is_none());
    // which version this is stands on the rocks, apart from everything else
    if let Some(i) = news.filter(|_| tidy && !(b.low && party)) {
        let under = room.h - (b.y + 560.0 * z);
        let high = under.min(52.0).max(room.finger).max(44.0);
        let w = board::wide(&i.name, Role::Label, theme) + 76.0;
        // (a low screen has no rocks to speak of: below the heroes)
        let middle = if b.low { b.x + 340.0 * z } else { room.w / 2.0 };
        let n = press(i.id, label(&i.name).lines(1).centered().wide()).look("plaque");
        b.stage.put(board::acts(i, n), middle - w / 2.0, room.h - (under + high) / 2.0, w, high);
        news = None;
    }
    let small = [news, more];
    below.extend(small.iter().flatten().map(|i| board::acts(i, press(i.id, label(&i.name).lines(1)).look("version")).least(room.finger.max(96.0), 0.0).own(Align::Start)));
    if !below.is_empty() {
        let h = if party { 170.0 } else { 0.0 } + small.iter().flatten().count() as f32 * (high.max(64.0) + 8.0);
        b.stage.put(column(below).gap(8.0).align(Align::Start, Align::End), (b.x + SIDE * z).max(0.0), to - h, room_there, h);
    }
    b.stage.done()
}
