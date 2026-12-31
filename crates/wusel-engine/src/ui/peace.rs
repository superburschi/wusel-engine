//! How long the peace lasts that people have agreed on before the match ([`Peace`]): a sign at the top
//! of the land as large as the numbers in the corner (`pulse.rs`), and for a while the word that it is over. Above
//! it stands, as long as it is so, that the player has cheats.

use super::Ui;
use super::pulse::{DARK, HIGH, SIZE};
use crate::objects::SpriteCache;
use crate::sprite::{Batch, SpriteRef};
use crate::text::{Align, ROW};
use wusel_match::agreed::Peace;

pub(crate) fn text(peace: Peace) -> String {
    match peace {
        Peace::Left(s) => {
            let time = if s < 3600 { format!("{}:{:02}", s / 60, s % 60) } else { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) };
            tr!("peace-left", time = time.as_str())
        }
        Peace::Over => tr!("peace-over"),
    }
}

/// Its letters, the white ones and the red ones for the last minutes, and how large those are.
const USUAL: (u8, f32) = (ROW, 15.0);
const WARNS: (u8, f32) = (13, 14.0);

/// What a sign says, its letters and its place.
type Sign = (String, (u8, f32), [f32; 4]);

impl Ui {
    /// How far down these signs reach.
    pub(crate) fn peace_reaches(&self) -> f32 {
        HIGH * (u8::from(self.script.peace.is_some()) + u8::from(self.script.cheats)) as f32
    }

    /// At the very top that the player has cheats, as red as the last minutes of the peace, and below it the peace.
    pub(super) fn top_signs(&mut self) -> Vec<Sign> {
        let cheats = self.script.cheats.then(|| (tr!("cheats-on"), WARNS));
        let peace = self.script.peace.map(|p| (text(p), if p.warns() { WARNS } else { USUAL }));
        let all: Vec<_> = cheats.into_iter().chain(peace).collect();
        // (as wide as with the widest numbers of that length: it stands still. Both are equally wide)
        let mut wide = |(text, font): &(String, (u8, f32))| (self.text.line_width(&super::pulse::widest(text), font.0) * SIZE / font.1 + 28.0).round();
        let w = all.iter().map(&mut wide).fold(0.0, f32::max);
        // in the middle of the land, right of the panel
        let x = (210.0 + (self.screen.0 as f32 - 210.0 - w) / 2.0).max(210.0).round();
        all.into_iter().enumerate().map(|(n, (text, font))| (text, font, [x, HIGH * n as f32, w, HIGH])).collect()
    }

    pub(super) fn draw_peace(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, cache: &mut SpriteCache, batch: &mut Batch, white: &SpriteRef) {
        for (text, font, r) in self.top_signs() {
            batch.push_rect(white, r, DARK);
            self.text.draw_styled(device, queue, &mut cache.atlas, batch, &text, font.0, r, Align::Center, true, SIZE / font.1, false, false);
        }
    }
}
