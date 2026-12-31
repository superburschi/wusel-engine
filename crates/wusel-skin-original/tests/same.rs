// SPDX-License-Identifier: GPL-3.0-or-later
//! The look Wusel and our menu for The Settlers IV differ only in what they are made of: on every page
//! everything stands at the same place and is as large. (Wusel's letters are a little wider, so that
//! here and there a name of it needs a second line: for this both have the same ones.) No files of a
//! game are needed.

#[path = "../examples/pictures/desk.rs"]
#[allow(dead_code)]
mod desk;

use desk::{Desk, every_size};
use std::{path::Path, rc::Rc};
use wusel_match::GameId;
use wusel_menu::{KINDS, sample, usual::Usual, world::World};
use wusel_skin_original::{Original, theme_of};
use wusel_skin_village::Village;
use wusel_ui::{
    geom::Rect,
    node::{Node, id},
    packed::Picture,
    page::Page,
    screen::Room,
    skin::{Backdrop, Go, Skin},
    theme::Theme,
};

/// The first page is the village itself (unless somebody wants it plain), and the settlers build the setup.
const OWN: [&str; 3] = ["start", "setup", "update"];

/// So many pixels may lie between the two.
const FAR: f32 = 1.0;

/// Wusel with the letters of the other menu.
struct Lettered(Village, Rc<dyn Skin>);

impl Lettered {
    fn new() -> Lettered {
        let fonts = |text: &str| text.lines().filter(|l| l.starts_with("text.") && (l.contains(".fonts = ") || l.contains(".strong = "))).map(|l| format!("{l}\n")).collect::<String>();
        let own = include_str!("../../wusel-skin-village/src/village.theme");
        Lettered(Village::with_theme(&format!("{own}\n{}", fonts(include_str!("../src/coat.theme")))), iv())
    }
}

impl Skin for Lettered {
    fn theme(&self) -> &Theme {
        self.0.theme()
    }

    fn arrange(&self, page: &Page, room: &Room) -> Option<Node> {
        self.0.arrange(page, room)
    }

    fn builds(&self, page: &Page) -> bool {
        self.0.builds(page)
    }

    fn backdrop(&self, page: &Page) -> Backdrop {
        self.0.backdrop(page)
    }

    fn go(&self, from: &str, to: &str) -> Go {
        self.0.go(from, to)
    }

    fn fonts(&self) -> Vec<(String, std::borrow::Cow<'static, [u8]>)> {
        self.1.fonts()
    }
}

fn worn(skin: Rc<dyn Skin>, sizes: Vec<(String, u32, u32)>) -> (Rc<dyn Skin>, Rc<dyn Skin>) {
    let pictures = move || sizes.iter().map(|(name, w, h)| (id(name), Picture::kept(*w, *h, Vec::new()).expect("a size"))).collect();
    (skin.clone(), Rc::new(Usual(skin, Some(Box::new(pictures)))))
}

fn iv() -> Rc<dyn Skin> {
    Rc::new(Original::with(GameId::S4, Path::new(""), "en", theme_of(GameId::S4)).drawn())
}

/// What is on the page, and where.
fn shape(d: &Desk) -> Vec<(String, Rect)> {
    let mut all = d.ui.boxes();
    all.extend(d.ui.places().into_iter().map(|(id, r)| (d.menu.name_of(id).to_string(), r)));
    all
}

fn compared(one: &[(String, Rect)], other: &[(String, Rect)]) -> Option<String> {
    if let Some(((a, _), (b, _))) = one.iter().zip(other).find(|(a, b)| a.0 != b.0) {
        return Some(format!("{a} here, {b} there"));
    }
    if one.len() != other.len() {
        return Some(format!("{} things here, {} there", one.len(), other.len()));
    }
    let far = |a: &Rect, b: &Rect| [a.x - b.x, a.y - b.y, a.right() - b.right(), a.bottom() - b.bottom()].map(f32::abs).into_iter().fold(0.0, f32::max);
    let worst = one.iter().zip(other).max_by(|a, b| far(&a.0.1, &a.1.1).total_cmp(&far(&b.0.1, &b.1.1)))?;
    let ((name, a), (_, b)) = worst;
    (far(a, b) > FAR).then(|| format!("{name}: {a:?} and {b:?}"))
}

/// The plain first page of Wusel is that of the menu of IV. (Only its name is
/// painted behind it in Wusel: where the entries of the other would lie over those letters, with very
/// large ones for reading, they make room for them, which the tests of that look watch over.)
#[test]
fn a_plain_first_page_stands_as_in_the_menu_of_iv() {
    let coat: Vec<(String, u32, u32)> = iv().pictures().into_iter().map(|(n, i)| (n, i.w, i.h)).collect();
    let wrong = every_size(|size, screen| {
        let mut out = Vec::new();
        for (name, world) in [("full", sample::plain as fn() -> World), ("new", sample::plain_new)] {
            for language in ["de", "en", "ru"] {
                let mut both = [worn(iv(), coat.clone()), worn(Rc::new(Lettered::new()), wusel_skin_village::frame_sizes())].map(|s| Desk::wearing(s, language, screen, world()));
                for kind in ["start", "single"] {
                    let [one, other] = both.each_mut().map(|d| {
                        d.show(kind);
                        let title = d.menu.shown().title.to_string();
                        shape(d).into_iter().filter(|(what, _)| !what.starts_with("Title ") || !what.contains(&title)).collect::<Vec<_>>()
                    });
                    let letters = both[1].ui.name_behind();
                    if letters.is_some_and(|l| both[0].ui.places().iter().any(|p| p.1.overlaps(&l, 0.0))) {
                        continue;
                    }
                    out.extend(compared(&one, &other).map(|w| format!("{kind} {name} {size} {language}: {w}")));
                }
            }
        }
        out
    });
    assert!(wrong.is_empty(), "{} pages differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// In our menus for the games each entry of the first page has one place, whatever game it is, and an empty one where a game
/// has no such entry. "Single player" opens another list from the same edge on, and the way back is where the way to another
/// game was. Else another button is under the pointer than the one somebody meant to press.
#[test]
fn entries_stay_where_they_are() {
    const FIRST: [&str; 9] = ["tutorial", "single", "online", "saves", "editor", "options", "games", "quit", "which-version"];
    let worlds = [("full", sample::original as fn(GameId) -> World), ("new", |g| World { last: None, saves: Vec::new(), ..sample::original(g) })];
    let wrong = every_size(|size, screen| {
        let mut out = Vec::new();
        for ((name, world), language) in worlds.iter().flat_map(|w| ["de", "en", "ru"].map(|l| (w, l))) {
            let mut known: Vec<Option<Rect>> = vec![None; FIRST.len()];
            for game in [GameId::S4, GameId::S3, GameId::S2, GameId::S1] {
                let skin: Rc<dyn Skin> = Rc::new(Original::with(game, Path::new(""), "en", theme_of(game)).drawn());
                let mut d = Desk::wearing(worn(skin, Vec::new()), language, screen, sample::drawn(world(game), true));
                // (the ways away are mere words: they begin at the same place, or end there)
                let far = |entry: &str, a: &Rect, b: &Rect| {
                    let along = match entry {
                        "games" | "back" => (a.x - b.x).abs(),
                        "quit" => (a.right() - b.right()).abs(),
                        // (a list that is longer than its room has a bar beside it)
                        _ => (a.x - b.x).abs().max((a.w - b.w).abs() - 50.0),
                    };
                    along.max((a.y - b.y).abs()) > 1.5
                };
                d.show("start");
                // (where there is no room beside them the last match is one more entry above the quiet ones, in a game that has one)
                let more = d.ui.rect(id("continue")).zip(d.ui.rect(id("options"))).is_some_and(|(c, o)| c.x < o.right());
                let mut apart = vec![None; FIRST.len()];
                for (known, entry) in (if more { &mut apart } else { &mut known }).iter_mut().zip(FIRST) {
                    // (what there is to try in Settlers IV may share the line of this one)
                    let Some(r) = d.ui.rect(id(entry)).filter(|_| entry != "single" || game != GameId::S4) else { continue };
                    match known {
                        Some(k) if far(entry, k, &r) => out.push(format!("{game:?} {name} {size} {language} {entry}: {k:?} and {r:?}")),
                        Some(_) => {}
                        None => *known = Some(r),
                    }
                }
                let seen = if more { &apart } else { &known };
                let [top, away, version] = [seen[0], seen[6], seen[8]];
                d.show("single");
                for (first, other) in [(top, "campaigns"), (away, "back"), (version, "which-version")] {
                    match (first, d.ui.rect(id(other))) {
                        (Some(a), Some(b)) if !far(other, &a, &b) => {}
                        (a, b) => out.push(format!("{game:?} {name} {size} {language} {other}: {a:?} and {b:?}")),
                    }
                }
            }
        }
        out
    });
    assert!(wrong.is_empty(), "{} times:\n{}", wrong.len(), wrong.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// The version stands in the lower left corner whatever there is to read, and what somebody has to read stands beside it, not over an entry.
#[test]
fn the_version_is_always_there() {
    let new = |g| World { update_came: true, update: wusel_menu::world::Update::There("9.9.9".into()), version: "0.5.1".into(), ..sample::original(g) };
    let old = |g| World { version: "0.5.1".into(), ..sample::original(g) };
    let wrong = every_size(|size, screen| {
        let mut out = Vec::new();
        for (game, language) in [GameId::S4, GameId::S2].into_iter().flat_map(|g| ["de", "ru"].map(|l| (g, l))) {
            let mut at = Vec::new();
            for world in [old(game), new(game)] {
                let skin: Rc<dyn Skin> = Rc::new(Original::with(game, Path::new(""), "en", theme_of(game)).drawn());
                let mut d = Desk::wearing(worn(skin, Vec::new()), language, screen, sample::drawn(world, true));
                d.show("start");
                at.push(d.ui.rect(id("which-version")).map(|r| (r.right(), r.y)));
                let news = d.ui.rect(id("news"));
                let entries = ["tutorial", "single", "online", "saves", "editor", "options", "games", "quit", "which-version"];
                for r in entries.iter().filter_map(|e| Some((e, d.ui.rect(id(e))?))) {
                    if news.is_some_and(|n| n.x < r.1.right() - 1.0 && r.1.x < n.right() - 1.0 && n.y < r.1.bottom() - 1.0 && r.1.y < n.bottom() - 1.0) {
                        out.push(format!("{game:?} {size} {language}: the news lie over {}", r.0));
                    }
                }
            }
            if at.iter().any(Option::is_none) {
                out.push(format!("{game:?} {size} {language}: {at:?}"));
            }
        }
        out
    });
    assert!(wrong.is_empty(), "{} times:\n{}", wrong.len(), wrong.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn every_page_stands_as_in_the_menu_of_iv() {
    let worlds: [(&str, fn() -> World); 3] = [("full", sample::full), ("empty", sample::empty), ("room", sample::room_world)];
    let coat: Vec<(String, u32, u32)> = iv().pictures().into_iter().map(|(n, i)| (n, i.w, i.h)).collect();
    let wrong = every_size(|size, screen| {
        let mut out = Vec::new();
        for (name, world) in worlds {
            for language in ["de", "en", "ru"] {
                let mut both = [worn(iv(), coat.clone()), worn(Rc::new(Lettered::new()), wusel_skin_village::frame_sizes())].map(|s| Desk::wearing(s, language, screen, world()));
                for kind in KINDS.into_iter().filter(|k| *k != "mind" && !OWN.contains(k) && (name != "room" || ["free", "people"].contains(k))) {
                    let [one, other] = both.each_mut().map(|d| {
                        d.show(kind);
                        shape(d)
                    });
                    out.extend(compared(&one, &other).map(|w| format!("{kind} {name} {size} {language}: {w}")));
                }
            }
        }
        out
    });
    assert!(wrong.is_empty(), "{} pages differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// What somebody goes through in the menu of a game. Not among them, for a reason: the first page and
/// what lies behind its entries ("start", "single"), whose name is the large one of the game and which
/// has no frame; and the page about the installed games ("files"), which is the first one ever seen and
/// has letters of its own size. On a phone the help has its sides where the name would be, so that more
/// of its list is seen: it is left out there.
const WALK: [&str; 16] = [
    "maps", "generator", "map-key", "free", "saves", "replays", "campaigns", "campaign", "options", "presets", "controls", "online", "honours", "players", "help", "credits",
];

/// From one page of a game's menu to the next the frame, the way back, the name and the first line below
/// it stay where they are.
#[test]
fn the_frame_stays_from_page_to_page() {
    let phone = desk::screens().into_iter().find(|s| s.0 == "phone").unwrap().1;
    let mut wrong = Vec::new();
    for game in [GameId::S1, GameId::S2, GameId::S3, GameId::S4, GameId::Wl] {
        let look: Rc<dyn Skin> = Rc::new(Original::with(game, Path::new(""), "de", theme_of(game)).drawn());
        let sizes: Vec<(String, u32, u32)> = look.pictures().into_iter().map(|(n, i)| (n, i.w, i.h)).collect();
        for (size, screen) in [("desktop", wusel_ui::screen::Screen::new(1920.0, 1080.0)), ("phone", phone)] {
            let mut first: Option<Vec<(&str, f32)>> = None;
            for kind in WALK.into_iter().filter(|k| *k != "help" || size != "phone") {
                // (no match is open: over one the help is a smaller window)
                let world = World { only: Some(game), lookup: None, ..sample::original(game) };
                let mut d = Desk::wearing(worn(look.clone(), sizes.clone()), "de", screen, world);
                d.show(kind);
                let title = d.menu.shown().title.to_string();
                let boxes = d.ui.boxes();
                let of = |what: &str| boxes.iter().find(|b| b.0 == what).map(|b| b.1);
                let (Some(frame), Some(name), Some(back)) = (of("Panel"), of(&format!("Title {title:?}")), d.ui.rect(wusel_ui::page::BACK)) else {
                    wrong.push(format!("{game:?} {size} {kind}: no frame, name ({title}) or way back"));
                    continue;
                };
                let under = name.bottom().max(back.bottom());
                let all = boxes.iter().map(|b| b.1).chain(d.ui.places().into_iter().map(|p| p.1));
                let below = all.map(|r| r.y).filter(|y| *y >= under - 1.0).fold(f32::INFINITY, f32::min);
                let now = vec![
                    ("frame left", frame.x), ("frame top", frame.y), ("frame right", frame.right()), ("frame bottom", frame.bottom()),
                    ("back left", back.x), ("back top", back.y), ("back bottom", back.bottom()),
                    ("name left", name.x), ("name top", name.y), ("name bottom", name.bottom()),
                    ("first line", below),
                ];
                let before = first.get_or_insert_with(|| now.clone());
                let moved: Vec<String> = before.iter().zip(&now).filter(|(a, b)| (a.1 - b.1).abs() > FAR).map(|(a, b)| format!("{} {} instead of {}", a.0, b.1, a.1)).collect();
                if !moved.is_empty() {
                    wrong.push(format!("{game:?} {size} {kind}: {}", moved.join(", ")));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} pages move:\n{}", wrong.len(), wrong.join("\n"));
}
