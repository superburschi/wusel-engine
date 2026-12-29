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
        if self.is_page_of_four()
            && let Some(e) = all.last_mut()
        {
            // (where they go is said to whoever is at it)
            (e.help, e.name) = (format!("{}. {}", e.name, e.help).into(), self.t("account-export").into());
        }
        if self.is_page_of_four() {
            // (what is won in the campaigns, as a file: there is a page for that kind of thing)
            all.extend([press("keep-progress", "save"), press("take-progress", "load")]);
        }
        all.extend(keeps.filter(|_| !nameless).map(|_| press("forget-saves", "delete")));
        if account.is_some() {
            all.extend([press("show-code", "show-code-press"), press("enter-code", "enter-code-press"), press("account-other", "account-new")]);
        }
        let first = all.iter().find(|e| !matches!(e.value, Value::Head)).map(|e| e.id).unwrap_or_default();
        let mut p = Page::new("account", "account", &self.t("account")).with("main", Body::Options(all.into())).first(first);
        if self.is_page_of_four() {
            // (for a look with a field for each of them)
            let field = |name: &str, none: &str| Item { help: self.t(none).into(), ..Item::new(self.id(name), &self.t(name)) };
            p.aside = vec![field("account-here", "account-here-none"), field("account-files", "account-files"), field("account-elsewhere", "account-elsewhere-none")];
        }
        p
    }

    pub(crate) fn on_account(&mut self, ui: &mut Ui, e: &Event, name: &str) {
        match (&e.what, name) {
            (What::Choose(n), "account-who") => self.out(Out::Account(*n)),
            (What::Switch(on), "keep-saves") => self.out(Out::KeepSaves(*on)),
            (What::Press, "name-first") => self.ask_name(ui),
            (What::Press, "zip-saves") => self.out(Out::ZipSaves),
            (What::Press, "keep-progress" | "take-progress") => self.on_campaigns(ui, e, name),
            (What::Press, "forget-saves") => {
                let q = self.question("forget-saves", "forget-saves-text", &["no", "delete"]);
                self.over(ui, None, Place::Center, Over::Ask(q, Then::Do(vec![Out::ForgetSaves])));
            }
            (What::Press, "show-code") if self.world.online.account.as_ref().is_some_and(|a| a.nameless.is_some()) => self.ask_name(ui),
            (What::Press, "show-code") => self.out(Out::ShowCode),
            (What::Press, "enter-code") => self.ask_code(ui),
            (What::Press, "account-other") => {
                let names = self.world.online.account.as_ref().map(|a| a.names.join(", ")).unwrap_or_default();
                let (text, input) = (self.tw("account-text", &[("names", &names)]), (String::new(), self.t("account-hint"), 16));
                let q = Question { text, input: Some(input), code: true, ..self.question("account-other", "", &["cancel", "account-new"]) };
                self.over(ui, None, Place::Center, Over::Ask(q, Then::Account));
            }
            _ => {}
        }
    }

    /// The code that another machine shows: from then on its account is the one here.
    pub(crate) fn ask_code(&mut self, ui: &mut Ui) {
        let there = [("page", self.t("account")), ("button", self.t("show-code-press"))];
        let text = self.tw("enter-code-text", &there.each_ref().map(|(k, v)| (*k, v.as_str())));
        let q = Question { text, input: Some((String::new(), "ABCD 2345".into(), 16)), code: true, ..self.question("enter-code", "", &["cancel", "account-link"]) };
        self.over(ui, None, Place::Center, Over::Ask(q, Then::Link));
    }

    /// The code for another machine, and for how many seconds it is good.
    pub fn show_code(&mut self, ui: &mut Ui, code: &str, left: u32) {
        // (two groups are read aloud and typed more easily than one)
        let mut code: String = code.chars().filter(|c| c.is_alphanumeric()).collect();
        if code.is_ascii() && code.len() > 5 {
            code.insert(code.len() / 2, ' ');
        }
        let q = Question { title: code, ..self.question("", "", &["ok", "error-copy"]) };
        self.over(ui, None, Place::Center, Over::Ask(q, Then::Code(false)));
        self.code_left(ui, left);
    }

    /// For so many more seconds the code that is shown is good, 0: it is over. `false`: nobody looks
    /// at one.
    pub fn code_left(&mut self, ui: &mut Ui, left: u32) -> bool {
        let names = [("page", self.t("account")), ("enter", self.t("enter-code-press")), ("have", self.t("go-online-have"))];
        let good = self.tw("code-text", &names.each_ref().map(|(k, v)| (*k, v.as_str())));
        let good = format!("{good}\n\n{}", self.tw("code-left", &[("time", &format!("{}:{:02}", left / 60, left % 60))]));
        let over = self.question("code-over", "code-over-text", &["ok", "code-new"]);
        let Some((q, then)) = self.sheets.iter_mut().find_map(|s| match &mut s.over {
            Over::Ask(q, then @ Then::Code(false)) => Some((q, then)),
            _ => None,
        }) else {
            return false;
        };
        if left > 0 {
            q.text = good;
        } else {
            (*q, *then) = (over, Then::Code(true));
        }
        self.refresh(ui);
        left > 0
    }
}
