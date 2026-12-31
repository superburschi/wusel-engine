// SPDX-License-Identifier: GPL-3.0-or-later

//! Everybody in the match below the pages, for whoever may cheat there: play on as one of them,
//! look at what they have and plan, and the cheats of the originals and of the engine, each with
//! the word the original wants for it. What they do is the client's ([`Out::Trick`]).

use crate::{
    menu::{Menu, Over, Question, Then},
    out::Out,
    thanks::SHOPS,
    words::plain,
    world::*,
};
use wusel_input::action::Action;
use wusel_ui::{
    node::{Sign, id},
    page::*,
    ui::{Event, Place, Ui, What},
};

/// The two that have a button of their own beside the list.
const FIRST: [&str; 2] = ["play", "look"];

/// What it takes to see the land of a match in 3D.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solid<'a> {
    /// Everything is here.
    Ready,
    /// So many megabytes have to be loaded.
    Load(u32),
    /// The same for somebody who has what an older version of the program needed.
    Renew(u32),
    /// This game has to come first.
    Buy(&'a str),
}

impl Menu {
    fn player_items(&self) -> Items {
        self.kept("player-list", &self.at.players, || {
            let make = |p: &Somebody| Item {
                pic: Some(id(&format!("color:{}", p.color))),
                sign: Some(if p.computer { Sign::Computer } else { Sign::Person }),
                badge: p.tribe.map_or("", |t| badge(tag(t.game))).into(),
                note: self.kind_of(p).into(),
                ..Item::new(self.id(&format!("player:{}", p.player)), &self.numbered(p))
            };
            self.world.players.iter().map(make).collect()
        })
    }

    /// `3 · Ann`
    fn numbered(&self, p: &Somebody) -> String {
        Menu::line(&[&p.player.to_string(), &p.name])
    }

    /// The tribe, and whether it is a person.
    fn kind_of(&self, p: &Somebody) -> String {
        let tribe = p.tribe.map_or(String::new(), |t| self.tribe_name(t));
        let who = if p.own { "player-you" } else if p.computer { "player-computer" } else { "player-person" };
        Menu::line(&[&tribe, &self.t(who)])
    }

    fn player_named(&self, name: &str) -> Option<&Somebody> {
        let n: u8 = name.strip_prefix("player:")?.parse().ok()?;
        self.player(n)
    }

    fn player(&self, n: u8) -> Option<&Somebody> {
        self.world.players.iter().find(|p| p.player == n)
    }

    fn trick(&self, (name, word): &(&'static str, String), rank: Rank) -> Item {
        let key = format!("trick-{name}");
        let i = if rank == Rank::Main { self.main(name, &key, None) } else { self.small(name, &key, None) };
        Item { note: word.as_str().into(), ..i }
    }

    pub(crate) fn players(&self) -> Page {
        let (l, items) = (&self.at.players, self.player_items());
        let first = items.chosen.map(|n| items.items[n].id).unwrap_or_default();
        if items.items.is_empty() {
            return Page::new("players", "players", &self.t("players")).with("story", self.empty("players", "players-help"));
        }
        let mut p = Page::new("players", "players", &self.t("players")).with("list", Body::Items(items.clone())).first(first);
        // (what is told is of the one whom the buttons mean, not of the one somebody points at)
        if let Some(who) = self.chosen_row(&items, l).and_then(|n| self.player_named(&n)) {
            let lines: Vec<String> = std::iter::once(self.kind_of(who)).chain(who.about.iter().cloned()).map(|l| plain(&l)).collect();
            p = p.with("story", Body::Story { title: self.numbered(who).into(), text: lines.join("\n").into(), pic: None });
            let of = |name: &str| who.tricks.iter().find(|t| t.0 == name);
            let mut act: Vec<Item> = Vec::new();
            for t in FIRST.into_iter().filter_map(of) {
                act.push(self.trick(t, if act.is_empty() { Rank::Main } else { Rank::Small }));
            }
            if who.tricks.iter().any(|t| !FIRST.contains(&t.0)) {
                act.push(match act.is_empty() {
                    true => self.main("tricks", "tricks", Some(Sign::Star)),
                    false => self.small("tricks", "tricks", Some(Sign::Star)),
                });
            }
            p = p.with("act", Body::Items(Items::new("player-act", act)));
        }
        if !self.world.no_debug {
            let more = vec![self.small("debug", "trick-debug", Some(Sign::Search))];
            p = p.with("more", self.small_items("player-more", more));
        }
        p.with("help", Body::Explain(2)).hint(Action::Confirm, &self.t("hint-choose"))
    }

    /// What can be done for one of them, with what the original wants to be typed.
    pub(crate) fn trick_sheet(&self, n: u8) -> Option<Page> {
        let p = self.player(n)?;
        let items: Vec<Item> = p.tricks.iter().filter(|t| !FIRST.contains(&t.0)).map(|t| self.trick(t, Rank::Small)).collect();
        Some(Page::new("seat", "seat", &self.numbered(p)).with("main", Body::Items(Items::new("tricks", items))).with("help", Body::Explain(2)))
    }

    pub(crate) fn on_players(&mut self, ui: &mut Ui, e: &Event, name: &str) {
        if e.what != What::Press {
            return;
        }
        let items = self.player_items();
        if name.starts_with("player:") && !self.choose_row("players", &items, name) {
            return;
        }
        if name == "debug" {
            return self.out(Out::Trick { player: 0, trick: name.into() });
        }
        let Some(who) = self.chosen_row(&items, &self.at.players).and_then(|n| self.player_named(&n)) else { return };
        let player = who.player;
        match name {
            "tricks" => self.over(ui, None, Place::At(e.id), Over::Tricks(player)),
            // (a second press on somebody)
            n if n.starts_with("player:") => {
                if who.tricks.iter().any(|t| t.0 == FIRST[0]) {
                    self.out(Out::Trick { player, trick: FIRST[0].into() });
                }
            }
            n => self.on_trick(player, n),
        }
    }

    /// Only what this player has.
    pub(crate) fn on_trick(&mut self, player: u8, name: &str) {
        if self.player(player).is_some_and(|p| p.tricks.iter().any(|t| t.0 == name)) {
            self.out(Out::Trick { player, trick: name.into() });
        }
    }

    /// Nobody cheats by mistake: the first time in a match they are asked.
    pub fn ask_cheats(&mut self, ui: &mut Ui) {
        let q = self.question("ask-cheats", "ask-cheats-text", &["no", "ask-cheats-yes"]);
        self.over(ui, None, Place::Center, Over::Ask(q, Then::Cheats));
    }

    /// Nor does a match go on from a moment that is over: whoever gives an order there is asked. (The answer goes
    /// the way of the other one.)
    pub fn ask_play_on(&mut self, ui: &mut Ui) {
        let q = self.question("ask-play-on", "ask-play-on-text", &["no", "ask-play-on-yes"]);
        self.over(ui, None, Place::Center, Over::Ask(q, Then::Cheats));
    }

    /// Whether they want the land of their match in 3D.
    pub fn ask_solid(&mut self, ui: &mut Ui, needs: Solid) {
        let with_size = |key: &str, n: u32| self.tw(key, &[("size", &n.to_string())]);
        let (text, answers) = match needs {
            Solid::Buy(source) => return self.sell_solid(ui, source),
            Solid::Ready => (self.t("ask-3d-text"), ["no", "ask-3d-on"]),
            Solid::Load(n) => ([self.t("ask-3d-text"), with_size("ask-3d-load", n)].join("\n\n"), ["no", "ask-3d-do"]),
            Solid::Renew(n) => (with_size("ask-3d-renew", n), ["later", "download"]),
        };
        let q = Question { text, ..self.question("ask-3d", "", &answers) };
        self.over(ui, None, Place::Center, Over::Ask(q, Then::Solid));
    }

    /// The land in 3D is made of games people have to own. What each of those that are missing is for, and where
    /// it is sold. `lacks`: the first of them.
    pub(crate) fn sell_solid(&mut self, ui: &mut Ui, lacks: &str) {
        let missing = [("s2-10th", lacks == "s2-10th"), ("s4", !self.world.installed("s4"))].into_iter().filter(|g| g.1).map(|g| g.0);
        let missing = missing.collect::<Vec<_>>();
        let games = missing.iter().map(|g| self.t(&format!("need-3d-{g}"))).collect::<Vec<_>>();
        let text = [vec![self.t("need-3d-text")], games, vec![self.t("need-3d-then")]].concat().join("\n\n");
        let shops = SHOPS.iter().filter(|s| missing.contains(&s.0)).collect::<Vec<_>>();
        let mut q = Question { text, ..self.question("need-3d", "", &["later", "need-3d-have"]) };
        q.answers.extend(shops.iter().map(|(game, shop, _)| self.tw(&format!("need-3d-buy-{game}"), &[("shop", shop)])));
        let then = Then::Buy(lacks.into(), shops.iter().map(|s| s.2).collect());
        self.over(ui, None, Place::Center, Over::Ask(q, then));
    }
}
