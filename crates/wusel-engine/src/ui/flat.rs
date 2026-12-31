// SPDX-License-Identifier: GPL-3.0-or-later

//! What lies over a match of Settlers IV in the one look for that ([`crate::flat`]), also with the interface of the
//! original: signs that stay there, and labels.

use super::Ui;
pub(super) use crate::flat::{ALL, INK, NAME, NOTICE, QUIET, Sides};
use crate::flat::{SIGN, TIP};
use crate::objects::SpriteCache;
use crate::sprite::Batch;
use crate::text::TextRenderer;

/// Letters: how high their line is, and whether they are bold.
pub(super) type Letters = (f32, bool);
/// The name in a label, and what is said about it.
pub(super) const TITLE: Letters = (19.0, true);
pub(super) const TEXT: Letters = (18.0, false);
/// From one line to the next.
pub(super) const LINE: f32 = 20.0;
/// What is free in a label: at the sides, and above and below.
pub(super) const PAD: [f32; 2] = [12.0, 8.0];

impl Ui {
    /// The ground of a sign that is always there.
    pub(super) fn draw_sign(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, batch: &mut Batch, at: [f32; 4], sides: Sides) {
        self.boxes.draw(gpu, &mut cache.atlas, batch, SIGN, at, sides);
    }

    /// The ground of a label that comes and goes.
    pub(super) fn draw_label(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, batch: &mut Batch, at: [f32; 4]) {
        self.boxes.draw(gpu, &mut cache.atlas, batch, TIP, at, ALL);
    }

    /// One line in the middle of the height of a place, from its left side on.
    pub(super) fn say(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, batch: &mut Batch, words: &str, (px, bold): Letters, colour: [u8; 3], [x, y, h]: [f32; 3]) {
        self.text.write(gpu.0, gpu.1, &mut cache.atlas, batch, words, px, bold, colour, [x, y + ((h - px) / 2.0).round()]);
    }

    /// How large a label with only a name is.
    pub(crate) fn name_size(&mut self, name: &str) -> [f32; 2] {
        [self.text.wide(name, TITLE.0, TITLE.1) + 2.0 * PAD[0], LINE + PAD[1]]
    }

    /// A label with only a name; `at`: its upper left corner.
    pub(crate) fn draw_name(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, batch: &mut Batch, name: &str, [x, y]: [f32; 2]) {
        let [w, h] = self.name_size(name);
        self.draw_label(gpu, cache, batch, [x, y, w, h]);
        self.say(gpu, cache, batch, name, TITLE, NAME, [x + PAD[0], y, h]);
    }
}

/// Words in lines that are at most so wide.
pub(super) fn lines(text: &mut TextRenderer, words: &str, wide: f32, (px, bold): Letters) -> Vec<String> {
    crate::painter::wrap(words, wide, |s| text.wide(s, px, bold))
}
