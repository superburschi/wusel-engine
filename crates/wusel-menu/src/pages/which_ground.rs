// SPDX-License-Identifier: GPL-3.0-or-later

//! "Which landscape?": Settlers IV has two sets of ground, and whoever comes to its menu for the first
//! time chooses what they want to see on every map, among four pictures of the same piece of land. It
//! is asked once: whoever goes back has the ground each map was made with, and all of it is among the
//! options ([`OPTION`]). Without the pictures nobody is asked: whoever is faster than they are waits
//! where they are ([`Menu::waits_for_grounds`]), and if they cannot be made each map stays as it is.

use super::shelf::is_strict;
use crate::{menu::Menu, world::*};
use std::rc::Rc;
use wusel_match::GameId;
use wusel_ui::{
    node::*,
    page::*,
    screen::Room,
    theme::Plate,
    ui::{Event, Ui, What},
};

/// The kind of the page.
pub const KIND: &str = "landscape";
/// What is asked; its values are the pictures from the left.
const OPTION: &str = "ground_set";
const WORDS: [&str; 4] = ["landscape-map", "landscape-first", "landscape-new-world", "landscape-snow"];

/// How much wider than high the pictures are.
const SHAPE: f32 = 1.5;
const GAP: f32 = 16.0;
/// What a picture has around it: the edge of its card, and the name below it.
const EDGE: f32 = 14.0;
const NAME: f32 = 80.0;
/// On a card that is not even so wide a name may need another line, and that is so high.
const NARROW: f32 = 290.0;
const LINE: f32 = 34.0;
const NOTE: f32 = 40.0;
/// What the frames of the looks take from the room at the most.
const FRAME: f32 = 60.0;

impl Menu {
    /// The page that somebody without another aim begins with: the start page, or before it the question.
    pub fn opening(&self) -> &'static str {
        if self.asks_ground() { KIND } else { "start" }
    }

    fn asks_ground(&self) -> bool {
        self.world.grounds == Grounds::There && self.world.only.or(self.world.home).is_some_and(|g| self.may_ask_ground(g))
    }

    /// Nobody has said yet which ground they want to see, and this is Settlers IV. Whoever wants
    /// everything as it was is not asked.
    fn may_ask_ground(&self, g: GameId) -> bool {
        let w = &self.world;
        let there = w.options.iter().any(|o| o.key == OPTION && o.off.is_none());
        let strict = w.presets.get(w.preset).is_some_and(is_strict);
        w.ground_is_open && w.over.is_none() && there && g == GameId::S4 && w.installed(tag(g)) && !strict
    }

    /// The question may be next, so it is time to make its pictures.
    pub fn wants_grounds(&self) -> bool {
        self.world.grounds == Grounds::Away && ["games", "files"].contains(&self.page()) && self.may_ask_ground(GameId::S4)
    }

    /// The menu of this game would begin with the question, but its pictures are not there yet: they
    /// stay on the page they are on until then ([`Menu::grounds`]).
    pub(crate) fn waits_for_grounds(&mut self, ui: &mut Ui, g: GameId) -> bool {
        let waits = self.world.grounds == Grounds::Coming && self.may_ask_ground(g);
        self.at.awaits = waits.then_some(g);
        if waits {
            ui.notify(&self.t("chains-coming"), 3.0);
        }
        waits
    }

    /// How it is with the pictures of the grounds.
    pub fn grounds(&mut self, ui: &mut Ui, now: Grounds) {
        self.world.grounds = now;
        let Some(g) = self.at.awaits.take_if(|_| now != Grounds::Coming) else { return };
        match self.page() {
            "games" => self.choose_game(ui, g),
            "files" => self.first_step(ui),
            _ => {}
        }
    }

    pub(crate) fn landscape(&self) -> Page {
        let items: Vec<Item> = (0u8..).zip(WORDS).map(|(n, word)| Item { pic: self.pic(Picture::Ground(n)), ..Item::new(self.id(&format!("ground:{n}")), &self.t(word)) }).collect();
        let first = items.first().map_or(Id::NONE, |i| i.id);
        let (scrolls, note) = (self.id("landscape-all"), self.t("landscape-later"));
        let mut p = Page::new(KIND, KIND, &self.t("landscape")).with("people", Body::Own(Rc::new(move |room: &Room| arrange(&items, &note, scrolls, room))));
        p.first = first;
        p
    }

    pub(crate) fn on_landscape(&mut self, ui: &mut Ui, e: &Event, name: &str) {
        let Some(n) = name.strip_prefix("ground:").filter(|_| e.what == What::Press) else { return };
        self.take_ground(ui, n.parse().unwrap_or(0));
    }

    /// The answer; it is kept also if it is the usual one, so nobody is asked again.
    pub(crate) fn take_ground(&mut self, ui: &mut Ui, n: i32) {
        self.world.ground_is_open = false;
        self.set_option(ui, OPTION, n);
        self.open(ui, "start");
    }
}

/// The pictures beside each other, or two by two where they are much larger like that; the first one is
/// chosen until somebody takes another.
fn arrange(items: &[Item], later: &str, scrolls: Id, room: &Room) -> Node {
    // (the frame a look has around this is part of the room)
    let across = room.w - FRAME;
    let size = |columns: usize| {
        let lines = items.len().div_ceil(columns) as f32;
        let wide = (across + GAP) / columns as f32 - GAP - 2.0 * EDGE;
        let fits = |name: f32| wide.min(((room.h - NOTE) / lines - GAP - name - 2.0 * EDGE) * SHAPE);
        let (words, name) = if fits(NAME) < NARROW { (3, NAME + LINE) } else { (2, NAME) };
        (fits(name), columns, lines, words, name)
    };
    let (beside, square) = (size(items.len().max(1)), size(2));
    let (wide, columns, lines, words, name_high) = if square.0 > beside.0 * 1.3 { square } else { beside };
    // (something is to be seen of them in every window: then they are moved)
    let wide = wide.clamp(130.0, 620.0);
    let high = wide / SHAPE;
    let card = |(n, i): (usize, &Item)| {
        let pic = match i.pic {
            Some(p) => picture(p, 100.0, high).wide(),
            None => space().height(Len::Units(high)),
        };
        let name = label(&i.name).lines(words).centered();
        // (a tick, too: not every look gives a card that is chosen another frame)
        let name = if n == 0 { row(vec![sign(Sign::Check, 26.0), name]).gap(8.0).align(Align::Center, Align::Center) } else { name.wide() };
        let name = column(vec![name]).align(Align::Stretch, Align::Center).least(0.0, name_high - 8.0);
        let mut card = press(i.id, column(vec![pic, name]).gap(8.0)).plate(Plate::Card).chosen(n == 0);
        card.first = n == 0;
        card
    };
    let cards = grid(100.0, columns, items.iter().enumerate().map(card).collect()).gap(GAP);
    let cards = cards.most(columns as f32 * (wide + 2.0 * EDGE + GAP) - GAP, 0.0).wide().own(Align::Center);
    let all = column(vec![cards, note(later).lines(2).centered().wide()]).gap(GAP);
    let needed = lines * (high + name_high + 2.0 * EDGE + GAP) + NOTE;
    if needed > room.h + 1.0 { scroll(scrolls, all).fill() } else { column(vec![all]).align(Align::Stretch, Align::Center).fill() }
}
