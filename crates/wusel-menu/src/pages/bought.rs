// SPDX-License-Identifier: GPL-3.0-or-later

//! Whoever plays says for each game that was found that they have bought it, before a copy of it is made in our own folder. The
//! page comes before the first menu, and once more with games found later or copied by an earlier version. Whoever puts it off
//! plays from the folder of the game and is asked again the next time.

use crate::{menu::Menu, out::Out, world::tag};
use std::collections::BTreeSet;
use wusel_input::action::Action;
use wusel_match::GameId;
use wusel_ui::{
    node::Sign,
    page::*,
    ui::{Event, Ui, What},
};

/// The kind of the page.
pub const KIND: &str = "bought";

#[derive(Default)]
pub struct Bought {
    ticked: BTreeSet<GameId>,
    /// Not now: until the program ends.
    later: bool,
}

impl Menu {
    pub(crate) fn asks_bought(&self) -> bool {
        // (in the menu of a game that somebody has said it of nobody is asked about the others; and nobody is asked before all
        // that was said is forgotten)
        let w = &self.world;
        let about = w.only.or(w.home).map_or(!w.to_confirm.is_empty(), |g| w.to_confirm.contains(&g));
        about && !self.at.bought.later && w.over.is_none() && !w.starts_over
    }

    pub(crate) fn bought(&self) -> Page {
        // (nobody is asked: it is only looked at)
        let all = if self.world.to_confirm.is_empty() { self.world.have() } else { self.world.to_confirm.clone() };
        let line = |g: &GameId| {
            let (t, game) = (tag(*g), self.t(&format!("game-{}", tag(*g))));
            Entry::new(self.id(&format!("bought:{t}")), &self.tw("bought-game", &[("game", &game)]), &self.t("bought-help"), Value::Switch(self.at.bought.ticked.contains(g)))
        };
        let entries: Vec<Entry> = all.iter().map(line).collect();
        let first = entries.first().map(|e| e.id).unwrap_or_default();
        let none = self.at.bought.ticked.is_empty();
        let ok = Item { locked: none, help: self.t(if none { "bought-none" } else { "bought-text" }).into(), ..self.main("bought-ok", "bought-ok", Some(Sign::Check)) };
        let later = Item { help: self.t("bought-later").into(), ..self.small("bought-later", "later", None) };
        Page::new(KIND, KIND, &self.t("bought"))
            .note(&self.t("bought-text"))
            .with("main", Body::Options(entries.into()))
            .with("act", Body::Items(Items::new("bought-act", vec![ok, later])))
            .with("help", Body::Explain(2))
            .first(first)
            .hint(Action::Confirm, &self.t("hint-choose"))
    }

    pub(crate) fn on_bought(&mut self, ui: &mut Ui, e: &Event, name: &str) {
        match (&e.what, name) {
            (What::Switch(on), _) => {
                let Some(g) = GameId::ALL.into_iter().find(|g| name.strip_prefix("bought:") == Some(tag(*g))) else { return };
                if *on { self.at.bought.ticked.insert(g) } else { self.at.bought.ticked.remove(&g) };
                self.refresh(ui);
            }
            (What::Press, "bought-ok") if !self.at.bought.ticked.is_empty() => {
                let games: Vec<GameId> = std::mem::take(&mut self.at.bought.ticked).into_iter().collect();
                self.world.to_confirm.retain(|g| !games.contains(g));
                self.out(Out::Confirmed(games));
                self.put_off(ui);
            }
            (What::Press, "bought-later") => self.put_off(ui),
            _ => {}
        }
    }

    /// On to what comes next; nobody is asked twice while the program runs.
    pub(crate) fn put_off(&mut self, ui: &mut Ui) {
        self.at.bought.later = true;
        self.open(ui, self.opening());
    }
}
