// SPDX-License-Identifier: GPL-3.0-or-later

//! Who is signed in at the platform's service (`account`), and what becomes of their savegames: in
//! the account as well, or as a ZIP file among the downloads. Nothing of it is asked anywhere else.

use crate::{
    menu::{Menu, Over, Question, Then},
    out::Out,
};
use wusel_ui::{
    page::*,
    ui::{Event, Place, Ui, What},
};

impl Menu {
    pub(crate) fn account(&self) -> Page {
        let account = self.world.online.account.as_ref();
        let press = |key: &str, word: &str| Entry::new(self.id(key), &self.t(key), &self.t(&format!("{key}-help")), Value::Press(self.t(word).into()));
        let mut all = Vec::new();
        if let Some(a) = account {
            let names: Vec<_> = a.names.iter().map(|n| n.as_str().into()).collect();
            match names.len() {
                0 | 1 => all.push(self.head("who", a.names.first().map_or("", |n| n))),
                _ => all.push(Entry::new(self.id("account-who"), &self.t("account-who"), "", Value::Choice { names, at: a.at })),
            }
        }
        let keeps = account.and_then(|a| a.keeps);
        let nameless = account.is_some_and(|a| a.nameless.is_some());
        if keeps.is_some() && nameless {
            all.push(press("name-first", "name-first-choose"));
        }
        if let Some(k) = keeps.filter(|k| k.on || !nameless) {
            // (said to everybody who looks at the switch, on a phone as well)
            let note = self.t(if k.full { "keep-saves-full" } else { "keep-saves-help" });
            all.push(Entry { note: note.into(), ..Entry::new(self.id("keep-saves"), &self.t("keep-saves"), "", Value::Switch(k.on)) });
        }
        all.push(press("zip-saves", "save"));
        all.extend(keeps.filter(|_| !nameless).map(|_| press("forget-saves", "delete")));
        all.extend(account.map(|_| press("account-other", "option-show")));
        let first = all.iter().find(|e| !matches!(e.value, Value::Head)).map(|e| e.id).unwrap_or_default();
        Page::new("account", "account", &self.t("account")).with("main", Body::Options(all.into())).first(first)
    }

    pub(crate) fn on_account(&mut self, ui: &mut Ui, e: &Event, name: &str) {
        match (&e.what, name) {
            (What::Choose(n), "account-who") => self.out(Out::Account(*n)),
            (What::Switch(on), "keep-saves") => self.out(Out::KeepSaves(*on)),
            (What::Press, "name-first") => self.ask_name(ui),
            (What::Press, "zip-saves") => self.out(Out::ZipSaves),
            (What::Press, "forget-saves") => {
                let q = self.question("forget-saves", "forget-saves-text", &["no", "delete"]);
                self.over(ui, None, Place::Center, Over::Ask(q, Then::Do(vec![Out::ForgetSaves])));
            }
            (What::Press, "account-other") => {
                // a new one with a name, or the code of another machine
                let names = self.world.online.account.as_ref().map(|a| a.names.join(", ")).unwrap_or_default();
                let (text, input) = (self.tw("account-text", &[("names", &names)]), (String::new(), self.t("account-hint"), 40));
                let q = Question { text, input: Some(input), code: true, ..self.question("account-other", "", &["cancel", "account-new", "account-link"]) };
                self.over(ui, None, Place::Center, Over::Ask(q, Then::Account));
            }
            _ => {}
        }
    }
}
