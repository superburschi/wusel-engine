// SPDX-License-Identifier: GPL-3.0-or-later

//! What can be typed into the line of the chat over a match: a small window with only what goes there
//! now. A press on a line writes it into the chat; whoever wants it sends it.

use crate::{
    menu::{Menu, Over, Question, Then},
    out::Out,
};
use wusel_ui::{
    page::*,
    ui::{Event, Place, Ui, What},
};

impl Menu {
    pub(crate) fn commands(&self) -> Page {
        let of = |cheats: bool| -> Vec<Item> {
            let one = |c: &&crate::world::Command| Item {
                note: self.t(&format!("typed-{}", c.key)).into(),
                badge: c.also.into(),
                ..Item::new(self.id(&format!("type:{}", c.word)), &format!("/{}", c.word))
            };
            self.world.commands.iter().filter(|c| c.cheat == cheats).map(|c| one(&c)).collect()
        };
        let mut page = Page { note: self.t("commands-help").into(), ..Page::new("commands", "commands", &self.t("commands")) };
        for (slot, all) in [("main", of(false)), ("cheats", of(true))] {
            if !all.is_empty() {
                page = page.with(slot, Body::Items(Items::new(slot, all)));
            }
        }
        // (the two columns are told apart by what stands over them)
        let head = |key: &str| Body::Story { title: self.t(key).into(), text: "".into(), pic: None };
        page.with("always", head("commands-always")).with("with-cheats", head("commands-cheats"))
    }

    pub(crate) fn on_commands(&mut self, e: &Event, name: &str) {
        if let (What::Press, Some(word)) = (&e.what, name.strip_prefix("type:")) {
            self.out(Out::Type(format!("/{word}")));
        }
    }

    /// Whoever gives up for good is asked once: it cannot be taken back.
    pub fn ask_fall(&mut self, ui: &mut Ui, all: bool) {
        let q: Question = match all {
            true => self.question("ask-vanish", "ask-vanish-text", &["no", "ask-vanish-yes"]),
            false => self.question("ask-fall", "ask-fall-text", &["no", "give-up"]),
        };
        self.over(ui, None, Place::Center, Over::Ask(q, Then::Cheats));
    }
}
