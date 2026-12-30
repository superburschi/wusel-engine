// SPDX-License-Identifier: GPL-3.0-or-later

//! The bar over the land of whoever watches a replay (`watch.rs`), as the client fills it.

use crate::desk::{SKINS, alone, screens};
use wusel_ui::{
    node::{Column, Id, Len, Sign, id},
    page::{Body, Cell, Entry, Item, Items, Page, People, Person, Value},
    screen::Screen,
    ui::Ui,
};

const TIME: Id = id("time");

/// Whole screens, and what is left of one for a small window.
fn views() -> Vec<(&'static str, Screen)> {
    let mut all = screens();
    all.push(("small window", Screen::new(960.0, 540.0)));
    all
}

fn buttons(slot: &str, all: &[(&str, Option<Sign>, &str)]) -> Body {
    let item = |(n, (name, sign, badge)): (usize, &(&str, Option<Sign>, &str))| Item { sign: *sign, badge: (*badge).into(), ..Item::new(id(slot).at(n), name) };
    Body::Items(Items::new(slot, all.iter().enumerate().map(item).collect()))
}

/// The settlements: as faces, or as lines to choose from.
fn people(slot: &'static str, count: u8) -> Body {
    let person = |n: u8| Person {
        id: id(slot).at(n.into()),
        seat: (n == 2).then_some(0),
        who: Default::default(),
        cells: vec![
            if n == 0 { Cell::Sign(Sign::Globe) } else { Cell::Place { number: n.into(), color: [200, 20 * (n % 12), 60, 255] } },
            Cell::Name(format!("Player {n}: Return to the Roots (normal, cheats)").as_str().into()),
            Cell::Note("Africans of The Settlers II · 1234 settlers, 567 soldiers".into()),
        ],
        under: None,
    };
    let first = u8::from(slot == "seats");
    Body::People(People { id: id(slot), columns: Vec::new(), rows: (first..=count).map(person).collect() })
}

fn state(page: Page, off: bool) -> Page {
    let slider = Value::Slider { v: 4000.0, from: 0.0, to: 9000.0, step: 1.0, unit: "".into() };
    let time = Entry { off, ..Entry::new(TIME, "A map with quite a long name", "Only Someone with a long name may do this", slider) };
    let mut page = page.with("state", Body::Story { title: "1:06:40 / 2:30:00".into(), text: "paused".into(), pic: None }).with("time", Body::Options([time].into()));
    page.marks.push((TIME, (0..40).map(|n| (n as f32 * 230.0, [220, 40, 40, 255])).collect()));
    page
}

fn page(title: &str) -> Page {
    Page::new(id("playback"), "land", title)
}

const PLAY: [(&str, Option<Sign>, &str); 6] = [
    ("−10 min", None, ""),
    ("−1 min", None, ""),
    ("", Some(Sign::Pause), ""),
    ("+1 min", None, ""),
    ("+10 min", None, ""),
    ("", Some(Sign::Eye), ""),
];

const PACE: [(&str, Option<Sign>, &str); 3] = [("−", None, ""), ("0.5×", None, ""), ("+", None, "")];

/// What whoever cheats can do in a match of their own.
const CHEATS: [(&str, Option<Sign>, &str); 4] = [("Win", None, ""), ("Give up", None, ""), ("Voir toute la carte", Some(Sign::Eye), ""), ("Marchandises, colons, bâtiments …", None, "")];

/// The most people who have a button each: those for fingers are large, and phones small.
fn many(screen: &Screen) -> u8 {
    if screen.touch { 10 } else { 20 }
}

/// What it can look like, and whether the land is what people look at then.
fn all(screen: &Screen) -> Vec<(&'static str, bool, Page)> {
    let news = || Body::Story { title: "".into(), text: "Someone with a long name has gone to 1:06:40".into(), pic: None };
    let watch = |count| state(page("").with("play", buttons("play", &PLAY)).with("pace", buttons("pace", &PACE)).with("whose", people("whose", count)), false);
    let more = buttons("more", &[("Statistics", None, ""), ("Von hier weiterspielen", None, ""), ("People", Some(Sign::Person), "12")]);
    let list = buttons("seats", &[("Someone with a long name", Some(Sign::Person), ""), ("Everybody may pause and jump", Some(Sign::Lock), ""), ("Code 192.168.178.135:47625", None, "")]);
    let back = |title| state(page(title).with("play", buttons("play", &PLAY)).with("pace", buttons("pace", &PACE)).with("news", news()), false);
    let ways = buttons("seats", &[("As it went at first, up to 1:13:20", None, ""), ("Another way from 1:03:12, up to 1:27:45", None, "this one is played")]);
    let choose = page("Play on from here: who plays which settlement?").with("play", buttons("play", &[("Ready", None, ""), ("Back", None, "")]));
    vec![
        ("alone", true, watch(4).with("more", buttons("more", &[("Statistics", None, ""), ("Von hier weiterspielen", None, "")]))),
        ("many players", true, watch(many(screen)).with("more", more.clone()).with("news", news())),
        ("a running match", true, page("").with("whose", people("whose", 8)).with("state", Body::Story { title: "0:12".into(), text: "1×".into(), pic: None })),
        ("who is there", false, Page { title: "Choose somebody to see what they see".into(), ..watch(4) }.with("more", more).with("seats", list).with("news", news())),
        ("back in a match", true, back("").with("more", buttons("more", &[("", Some(Sign::Layers), "12"), ("Volver al presente", None, "")]))),
        ("the ways of a match", false, back("The ways this match has gone. Which one goes on?").with("more", buttons("more", &[("", Some(Sign::Layers), "12"), ("", Some(Sign::Up), "")])).with("seats", ways)),
        ("playing on", false, state(choose.with("seats", people("seats", 8)), true).with("news", news())),
        ("cheats", false, watch(8).with("more", buttons("more", &[("Statistics", None, ""), ("Cheats", None, "")])).with("menu", buttons("menu", &CHEATS))),
        ("folded", true, page("").with("fold", buttons("fold", &[("1:06:40", Some(Sign::Down), "")]))),
    ]
}

/// The panel beside the bar, for whoever tries things in a match of their own.
fn trying() -> Page {
    let signs = |slot: &str, chosen: usize| {
        let all = [("Let it run", Sign::Play), ("Change things by hand", Sign::Brush), ("Players", Sign::Person), ("Compare", Sign::Layers)];
        let one = |(n, (name, sign)): (usize, (&str, Sign))| Item { sign: Some(sign), ..Item::new(id(slot).at(n), name) };
        Body::Items(Items { chosen: Some(chosen), ..Items::new(slot, all.into_iter().enumerate().map(one).collect()) })
    };
    let slider = Value::Slider { v: 30.0, from: 1.0, to: 240.0, step: 1.0, unit: " min".into() };
    let set = Entry::new(id("far"), "How far around", "", slider);
    // (the longest in any language, too)
    let until = [("Until a house is finished", None, ""), ("Jusqu’à ce qu’une ressource manque", None, "")];
    let acts = [("Go on until 1:06:40", Some(Sign::Faster), "")].into_iter().chain(until).collect::<Vec<_>>();
    let words = Body::Story { title: "Simulation".into(), text: "Now click on the map: large residence".into(), pic: None };
    let page = state(page("").with("play", buttons("play", &PLAY)).with("pace", buttons("pace", &PACE)), false).with("drawer", signs("part", 1));
    page.with("owner", people("owner", 8)).with("drawer", signs("what", 0)).with("set", Body::Options([set].into())).with("act", buttons("act", &acts)).with("beside", words)
}

#[test]
fn nothing_is_cut_or_covered() {
    let mut wrong = Vec::new();
    for (name, screen) in views() {
        for skin in SKINS {
            for (what, _, page) in all(&screen).into_iter().chain([("trying things", false, trying())]) {
                let ui = alone(skin, "en", screen, page);
                wrong.extend(ui.problems().into_iter().map(|p| format!("{what}, {name}, {skin}: {p}")));
            }
        }
    }
    assert!(wrong.is_empty(), "{} mistakes:\n{}", wrong.len(), wrong.join("\n"));
}

/// Who plays which settlement from here on.
fn resume(count: u8) -> Page {
    let column = |title: &str, w: Len, least: f32, align: f32, drop: u8| Column { title: title.into(), w, least, align, drop, above: false };
    let columns = vec![
        column("", Len::Units(56.0), 56.0, 0.0, 0),
        column("Settlement", Len::Fill(1.0), 200.0, 0.0, 0),
        column("People", Len::Units(150.0), 130.0, 0.0, 3),
        column("Settlers", Len::Units(110.0), 90.0, 1.0, 2),
        column("Soldiers", Len::Units(110.0), 90.0, 1.0, 1),
        column("Team", Len::Units(130.0), 110.0, 0.0, 0),
        column("Who plays", Len::Units(330.0), 250.0, 0.0, 0),
    ];
    let names = |all: &[&str]| all.iter().map(|n| (*n).into()).collect();
    let mut choices = Vec::new();
    let mut choice = |slot: &str, n: u8, all: &[&str]| {
        let id = id(slot).at(n.into());
        choices.push(Entry::new(id, "", "", Value::Choice { names: names(all), at: 0 }));
        Cell::Press { id, name: all[0].into(), help: "".into() }
    };
    let rows = (1..=count).map(|n| {
        let mut cells = vec![Cell::Place { number: n.into(), color: [200, 20 * (n % 12), 60, 255] }, Cell::Name("Someone with a long name".into()), Cell::Note("Africans".into())];
        cells.extend([Cell::Note("1234".into()), Cell::Note("567".into()), choice("team", n, &["1", "2"])]);
        cells.push(if n == 2 { Cell::Name("Anna".into()) } else { choice("keeper", n, &["Computer (normal)", "Nobody"]) });
        Person { id: id("seat").at(n.into()), seat: (n == 2).then_some(0), who: Default::default(), cells, under: None }
    });
    let people = Body::People(People { id: id("resume"), columns, rows: rows.collect() });
    let page = Page { note: "You play Someone with a long name. The replay stays as it is.".into(), ..page("Play on from 1:06:40") };
    page.with("resume", people).with("choices", Body::Options(choices.into())).with("foot", buttons("foot", &[("Back", None, ""), ("Play", None, "")]))
}

/// Who plays on is a table with everybody in it, as far as the screen has room for them.
#[test]
fn all_settlements_can_be_chosen() {
    for (name, screen) in views() {
        for skin in SKINS {
            for count in [2, 8, 20] {
                let ui = alone(skin, "en", screen, resume(count));
                assert_eq!(ui.problems(), Vec::<String>::new(), "{count}, {name}, {skin}");
                let (p, s) = (ui.panels()[0], ui.screen());
                let foot = ui.rect(id("foot").at(0)).unwrap();
                assert!(foot.bottom() <= p.bottom() && p.bottom() <= s.h, "{count}, {name}, {skin}: {foot:?} {p:?}");
                let last = ui.rect(id("seat").at(count.into())).unwrap();
                let all = last.bottom() <= foot.y;
                assert!(all || p.h > 0.8 * s.area().h, "{count}, {name}, {skin}: {last:?} {foot:?} {p:?}");
                assert!(all || count > 2 && !(count == 8 && ["desktop", "tv", "uhd"].contains(&name)), "{count}, {name}, {skin}: {last:?} {foot:?}");
            }
        }
    }
}

/// At the upper edge, in the middle, and small.
#[test]
fn the_land_is_free() {
    for (name, screen) in views() {
        for (what, looks, page) in all(&screen) {
            let ui = alone("night", "en", screen, page);
            let all = ui.panels();
            // (what whoever cheats can do has a plate of its own)
            assert_eq!(all.len(), if what == "cheats" { 2 } else { 1 }, "{what}, {name}");
            let (p, s) = (all[0], ui.screen());
            assert!(p.y < 0.1 * s.h && p.bottom() <= s.h, "{what}, {name}: {p:?}");
            assert!(((p.x + p.w / 2.0) - s.w / 2.0).abs() < 0.06 * s.w, "{what}, {name}: {p:?}");
            let small = s.h < 600.0 || s.zoom > 1.0 || s.touch;
            // (twenty of them need a second line)
            let most = if small { 0.49 } else if what == "many players" { 0.36 } else { 0.25 };
            assert!(!looks || p.bottom() < s.h * most, "{what}, {name}: {p:?}");
        }
    }
}

#[test]
fn everything_can_be_reached() {
    let has = |ui: &Ui, id: Id| ui.rect(id).is_some_and(|r| r.w > 20.0 && r.h > 10.0);
    for (name, screen) in views() {
        let ui = alone("night", "en", screen, all(&screen).remove(1).2);
        let there: Vec<_> = (0..=many(&screen) as usize).filter(|n| has(&ui, id("whose").at(*n))).collect();
        // (letters twice as large leave room for one line of them, and whoever is looked at is there)
        let least = if screen.zoom < 2.0 { many(&screen) as usize + 1 } else { 8 };
        assert!(there.len() >= least && there.contains(&0) && there.contains(&2), "{name}: {there:?}");
        assert!((0..PLAY.len()).all(|n| has(&ui, id("play").at(n))) && has(&ui, TIME) && has(&ui, id("more").at(1)), "{name}");
    }
}
