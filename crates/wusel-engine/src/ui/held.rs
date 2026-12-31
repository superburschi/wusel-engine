// SPDX-License-Identifier: GPL-3.0-or-later

//! Whoever holds Ctrl, Shift or Alt for a moment sees what can be done with it (the option
//! `held_help`): a small box in the lower right corner, above the messages.

use super::Ui;
use super::flat::{self, LINE, TEXT, TITLE};
use crate::objects::SpriteCache;
use crate::sprite::Batch;
use wusel_input::key::Mods;

/// Between what is pressed and what it does, and below the title.
const GAP: f32 = 14.0;
const BELOW: f32 = 4.0;
/// Between the box and the edges of the view.
const EDGE: f32 = 6.0;

pub struct BesideHeld {
    pub mods: Mods,
    pub title: String,
    /// What is pressed as well, and what it does then.
    pub rows: Vec<[String; 2]>,
}

/// Where the box has its corner: at the right, above `bottom`, and never outside of the view.
fn corner([w, h]: [f32; 2], right: f32, bottom: f32) -> [f32; 2] {
    [(right - w - EDGE).max(0.0).round(), (bottom - h - EDGE).max(0.0).round()]
}

impl Ui {
    pub(super) fn draw_beside_held(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, batch: &mut Batch) {
        // (the explanation of a button may have the same corner)
        if self.tip.is_some() || self.beside_held.as_ref().is_none_or(|b| b.rows.is_empty()) {
            return;
        }
        let Some(b) = self.beside_held.take() else { return };
        let mut widest = |i: usize| b.rows.iter().map(|r| self.text.wide(&r[i], TEXT.0, TEXT.1)).fold(0.0, f32::max).ceil();
        let (keys, words) = (widest(0), widest(1));
        let wide = (keys + GAP + words).max(self.text.wide(&b.title, TITLE.0, TITLE.1));
        let (first, line) = (LINE + BELOW, LINE);
        let [left, above] = flat::PAD;
        let size = [2.0 * left + wide, first + line * b.rows.len() as f32 + 2.0 * above];
        let screen = [self.screen.0 as f32, self.screen.1 as f32];
        let bottom = self.messages_top_at(screen[0] - size[0] - EDGE).unwrap_or(screen[1]);
        let [x, y] = corner(size, screen[0], bottom);
        self.draw_label((device, queue), cache, batch, [x, y, size[0], size[1]]);
        let (x, mut y) = (x + left, y + above);
        self.say((device, queue), cache, batch, &b.title, TITLE, flat::NAME, [x, y, LINE]);
        y += first;
        for [key, does] in &b.rows {
            self.say((device, queue), cache, batch, key, TEXT, flat::INK, [x, y, line]);
            self.say((device, queue), cache, batch, does, TEXT, flat::QUIET, [x + keys + GAP, y, line]);
            y += line;
        }
        self.beside_held = Some(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_in_the_view() {
        assert_eq!(corner([200.0, 100.0], 1280.0, 720.0), [1074.0, 614.0]);
        assert_eq!(corner([200.0, 100.0], 1280.0, 600.0), [1074.0, 494.0], "above the messages");
        assert_eq!(corner([700.0, 500.0], 640.0, 480.0), [0.0, 0.0]);
    }
}
