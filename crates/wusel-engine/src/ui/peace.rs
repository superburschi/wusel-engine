//! How long the peace lasts that people have agreed on before the match ([`Peace`]): a sign at the top
//! of the land as large as the numbers in the corner (`pulse.rs`), and for a while the word that it is over.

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

impl Ui {
    /// How far down that sign reaches.
    pub(crate) fn peace_reaches(&self) -> f32 {
        if self.script.peace.is_some() { HIGH } else { 0.0 }
    }

    /// What the sign says, its letters and its place.
    pub(super) fn peace_sign(&mut self) -> Option<(String, (u8, f32), [f32; 4])> {
        let peace = self.script.peace?;
        let (text, font) = (text(peace), if peace.warns() { WARNS } else { USUAL });
        // (as wide as with the widest numbers of that length: it stands still)
        let w = (self.text.line_width(&super::pulse::widest(&text), font.0) * SIZE / font.1 + 28.0).round();
        // in the middle of the land, right of the panel
        let x = (210.0 + (self.screen.0 as f32 - 210.0 - w) / 2.0).max(210.0).round();
        Some((text, font, [x, 0.0, w, HIGH]))
    }

    pub(super) fn draw_peace(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, cache: &mut SpriteCache, batch: &mut Batch, white: &SpriteRef) {
        let Some((text, font, r)) = self.peace_sign() else { return };
        batch.push_rect(white, r, DARK);
        self.text.draw_styled(device, queue, &mut cache.atlas, batch, &text, font.0, r, Align::Center, true, SIZE / font.1, false, false);
    }
}
