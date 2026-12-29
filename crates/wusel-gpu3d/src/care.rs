// SPDX-License-Identifier: GPL-3.0-or-later

//! How much care is taken with a picture: all of it on a card that has the time for it, less on a phone.
//! What the shaders leave out is known when they are built, so that it costs nothing at all.

use wusel_gpu::gpu::Gpu;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Care {
    /// Samples of a pixel for smooth edges: 4 or 1
    pub samples: u32,
    /// Side of a picture of the sun, in pixels
    pub shade: u32,
    /// Have shadows soft edges?
    pub soft: bool,
    /// Has water waves of many sizes, strokes of light and a sky in it? Otherwise only a few of all that
    pub waves: bool,
    /// Have clouds small tatters, and shadows that go over the land?
    pub clouds: bool,
    /// Does high grass grow around the eye?
    pub grass: bool,
    /// Has everything the small bumps, the gloss and the light of its own that its pictures know? The bumps of the
    /// ground are painted on its pages
    pub bumps: bool,
    /// Are pages of the ground painted with everything there is? Otherwise with the two kinds there are most of
    pub pages: bool,
    /// Into how many parts a new one is divided, of which each picture paints one; with 1 each picture paints as
    /// many whole ones as the card seems to have time for
    pub parts: u32,
    /// So many pages the ground has at most
    pub kept: u32,
    /// Side of the largest pictures the ground is painted with, in pixels
    pub ground: u32,
    /// The same for those of everything else, unless the card knows them packed
    pub paint: u32,
    /// Dots of a small picture of a whole thing, along a side
    pub stamps: u32,
    /// So many times as large as usual are the dots of the ground
    pub dots: f32,
    /// So many times as far as usual the nets of ground and water may be off
    pub nets: f32,
    /// Things are as coarse as if they were so many times smaller
    pub coarse: f32,
    /// How sharp a surface stays at a flat angle, at most: 1 to 16
    pub sharp: u16,
    /// The smallest part of the window that is drawn, each way
    pub least: f32,
}

impl Care {
    pub const FULL: Care = Care {
        samples: 4,
        shade: 2048,
        soft: true,
        waves: true,
        clouds: true,
        grass: true,
        bumps: true,
        pages: true,
        parts: 1,
        kept: 256,
        ground: 1024,
        paint: u32::MAX,
        stamps: 48,
        dots: 1.0,
        nets: 1.0,
        coarse: 1.0,
        sharp: 16,
        least: 0.4,
    };

    /// For the card of a phone, which has a twentieth of the time.
    pub const LEAN: Care = Care {
        samples: 1,
        shade: 1024,
        soft: false,
        waves: false,
        clouds: false,
        grass: false,
        bumps: false,
        pages: false,
        parts: 4,
        kept: 96,
        ground: 512,
        paint: 512,
        stamps: 32,
        dots: 1.8,
        nets: 2.0,
        coarse: 1.6,
        sharp: 2,
        least: 0.4,
    };

    /// What this card has time for.
    pub fn of(gpu: &Gpu) -> Care {
        // (a processor that plays a card is no faster than a phone)
        let slow = cfg!(target_os = "android") || gpu.adapter.get_info().device_type == wgpu::DeviceType::Cpu;
        if slow { Care::LEAN } else { Care::FULL }
    }

    /// A shader for it: the constants at the top of `common.wgsl` tell what there is.
    pub(crate) fn shader(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for (name, is) in self.told() {
            let from = format!("const {name} = ");
            if let Some(at) = text.find(&from).map(|at| at + from.len())
                && let Some(end) = text[at..].find(';')
            {
                text.replace_range(at..at + end, &is);
            }
        }
        text
    }

    fn told(&self) -> [(&'static str, String); 4] {
        [
            ("SOFT", self.soft.to_string()),
            ("WAVES", self.waves.to_string()),
            ("CLOUDS", self.clouds.to_string()),
            // Without samples a pixel is there or not
            ("EDGE", if self.samples > 1 { "0.0" } else { "0.5" }.to_owned()),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaders_know_all_of_it() {
        let common = include_str!("common.wgsl");
        assert_eq!(Care::FULL.shader(common), common);
        let lean = Care::LEAN.shader(common);
        for (name, is) in Care::LEAN.told() {
            assert!(lean.contains(&format!("const {name} = {is};")), "{name}");
            assert!(!common.contains(&format!("const {name} = {is};")), "{name}");
        }
    }
}
