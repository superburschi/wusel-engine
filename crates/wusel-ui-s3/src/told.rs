// SPDX-License-Identifier: GPL-3.0-or-later

//! What is on the screen in words, for whoever asks what the buttons do.

use crate::{
    game::{Action, Game},
    geom::Rect,
    item::{Act, Kind},
    ui::Ui,
};

/// Something that has a name.
#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    /// In the interface's own pixels, from the corner of the view.
    pub at: Rect,
    pub name: String,
}

/// The title of the page that is open and everything with a name, the page first.
pub fn told(ui: &Ui, game: &dyn Game) -> (String, Vec<Told>) {
    let mut title = String::new();
    let (mut page, mut panel) = (Vec::new(), Vec::new());
    let shown = ui.shown(game);
    let own = ui.lasting(game);
    for (n, i) in shown.items.iter().enumerate() {
        if matches!(i.act, Act::Game(Action::Help)) {
            continue;
        }
        let name = match &i.kind {
            Kind::Button(b) if !b.label.is_empty() && !i.tip.is_empty() => format!("{} {}", b.label, i.tip),
            _ if !i.tip.is_empty() => i.tip.clone(),
            Kind::Button(b) => b.label.clone(),
            Kind::Text { text, wrap: false, .. } if n >= own && title.is_empty() => {
                title = text.trim().into();
                continue;
            }
            _ => continue,
        };
        if !name.trim().is_empty() {
            let told = Told { at: i.at, name: name.trim().into() };
            if n < own { panel.push(told) } else { page.push(told) }
        }
    }
    page.extend(panel);
    (title, page)
}
