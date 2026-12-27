// SPDX-License-Identifier: GPL-3.0-or-later

//! The service for matches over the internet hears nothing from here before somebody has read, in
//! one sentence, who runs it and what goes there, and has said yes. They are asked when they come
//! to the page `online` for the first time, and before whatever needs the service. Matches in the
//! local network and by address never do. The option `online_service` switches it off.

use crate::{
    menu::{Menu, Over, Question, Then},
    out::Out,
    world::{Door, Service},
};
use wusel_ui::{
    node::Sign,
    page::Item,
    ui::{Place, Ui},
};

const KEY: &str = "online_service";
/// As many letters as a name there has at most.
const LETTERS: usize = 16;

impl Menu {
    /// Somebody has to say yes first.
    pub(crate) fn asks_first(&self, door: Door) -> bool {
        matches!(self.world.online.service, Service::New { .. }) && !matches!(door, Door::Here | Door::Lan)
    }

    /// The page `online` is open: the first time it asks by itself.
    pub(crate) fn came_online(&mut self, ui: &mut Ui) {
        if !std::mem::replace(&mut self.at.online.asked, true) {
            self.ask_online(ui, Vec::new());
        }
    }

    /// Whether they want to play over the internet; `then` follows if they do. Does nothing where
    /// nobody has to be asked.
    pub fn ask_online(&mut self, ui: &mut Ui, then: Vec<Out>) {
        let Service::New { about, name } = self.world.online.service.clone() else { return };
        self.ask_yes(ui, about, name, then);
    }

    /// Whoever is signed in has no name there yet: the same question, which lets them choose one.
    pub fn ask_name(&mut self, ui: &mut Ui) {
        let Some(n) = self.world.online.account.as_ref().and_then(|a| a.nameless.clone()) else { return };
        self.ask_yes(ui, n.about, Some(n.name), Vec::new());
    }

    fn ask_yes(&mut self, ui: &mut Ui, about: String, name: Option<String>, then: Vec<Out>) {
        let mut text = about;
        if name.is_some() {
            text = format!("{text}\n\n{}", self.t("go-online-name"));
        }
        let input = name.map(|n| (n, self.t("go-online-hint"), LETTERS));
        let q = Question { text, input, code: true, ..self.question("go-online", "", &["go-online-no", "go-online-have", "go-online-yes"]) };
        self.at.online.asked = true;
        self.over(ui, None, Place::Center, Over::Ask(q, Then::GoOnline(then)));
    }

    /// They want to: the client opens the service, and then comes what they were about to do.
    pub(crate) fn go_online(&mut self, ui: &mut Ui, typed: String, then: Vec<Out>) {
        let online = &mut self.world.online;
        let name = match &online.service {
            Service::New { name, .. } => name.clone(),
            // (`ask_name`)
            _ => online.account.as_ref().and_then(|a| a.nameless.as_ref()).map(|n| n.name.clone()),
        };
        if matches!(online.service, Service::New { .. }) {
            online.service = Service::On;
        }
        // (nothing typed: the name that was there)
        let name = if typed.is_empty() { name.unwrap_or_default() } else { typed };
        self.out(Out::GoOnline(name));
        for o in then {
            if let Out::Door(d) = o { self.set_door(d) } else { self.out(o) }
        }
        self.refresh(ui);
    }

    /// The button of the page `online` while the service is not used.
    pub(crate) fn online_button(&self) -> Option<Item> {
        match self.world.online.service {
            Service::New { .. } => Some(self.small("go-online", "go-online", Some(Sign::Globe))),
            Service::Off => Some(self.small("online-on", "online-on", Some(Sign::Globe))),
            Service::None | Service::On => None,
        }
    }

    /// `true`: it was one of those buttons.
    pub(crate) fn on_online_button(&mut self, ui: &mut Ui, name: &str) -> bool {
        match name {
            "go-online" => self.ask_online(ui, Vec::new()),
            "online-on" => {
                // (the client says how it is then: nobody may have been asked yet)
                self.at.online.asked = false;
                self.set_option(ui, KEY, 1);
            }
            _ => return false,
        }
        true
    }
}
