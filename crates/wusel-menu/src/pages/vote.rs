// SPDX-License-Identifier: GPL-3.0-or-later

//! Somebody in a match with others wants cheats: everybody is asked, and sees who has agreed. No answer
//! is a no.

use crate::{menu::Menu, out::Out};
use wusel_ui::{
    node::Sign,
    page::*,
    ui::{Event, What},
};

impl Menu {
    pub(crate) fn vote(&self) -> Page {
        let Some(v) = &self.world.vote else { return Page::new("vote", "vote", "") };
        let mut page = Page { note: self.t("vote-help").into(), ..Page::new("vote", "vote", &self.tw("vote", &[("name", &v.by)])) };
        let one = |p: &crate::world::Voter| Person {
            id: self.id(&format!("voter:{}", p.player)),
            seat: None,
            who: Who::Nobody,
            cells: vec![Cell::Place { number: p.player.into(), color: p.color }, Cell::Name(p.name.as_str().into()), if p.yes { Cell::Sign(Sign::Ready) } else { Cell::Note("…".into()) }],
            under: None,
        };
        page = page.with("people", Body::People(People { id: self.id("voters"), columns: Vec::new(), rows: v.people.iter().map(one).collect() }));
        page = page.with("news", Body::Story { title: "".into(), text: self.tw("vote-left", &[("seconds", &v.seconds.to_string())]).into(), pic: None });
        let foot = vec![self.small("vote-no", "vote-no", None), self.main("vote-yes", "vote-yes", None)];
        page.with("foot", Body::Items(Items::new("vote-foot", foot)))
    }

    pub(crate) fn on_vote(&mut self, e: &Event, name: &str) {
        if e.what == What::Press && ["vote-no", "vote-yes"].contains(&name) {
            self.out(Out::Vote(name == "vote-yes"));
        }
    }
}
