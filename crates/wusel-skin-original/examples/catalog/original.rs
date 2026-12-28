// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages before a match as Settlers IV itself lays them out: its files say where each picture and
//! each line of text stands. What the game writes there while it runs is not in them.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use wusel_formats::{gfx::GfxFile, guidat::{Container, GuiDat}};
use wusel_formats_hd::folder::{HdFolder, Size};
use wusel_input::draw::Image;
use wusel_skin_original::art;

/// The files with such pages: the game, the Trojans, the two Mission CDs, the campaigns after them.
const FILES: [(&str, &str); 5] = [
    ("base", "GUISetStartscreens.DAT"),
    ("trojans", "GUISetAOStartscreens.DAT"),
    ("mission", "GUISetMDStartscreens.DAT"),
    ("world", "GUISetMD2Startscreens.DAT"),
    ("more", "GUISetXMD3Startscreens.DAT"),
];

/// The pages of one of these files, and the set of pictures they are made of.
pub struct Book {
    pub name: &'static str,
    number: u32,
    set: GfxFile,
    pages: Vec<Container>,
}

fn image(set: &GfxFile, n: u16) -> Option<Image> {
    set.image(n as usize).ok().map(|i| Image { w: i.width, h: i.height, rgba: i.rgba })
}

/// All there are. No file says which set of pictures belongs to it: it is the one in which each has the
/// size that its place has.
pub fn books(folder: &Path) -> Vec<Book> {
    let sets: Vec<(u32, GfxFile)> = (0..64).filter_map(|n| Some((n, GfxFile::open(&folder.join("Gfx"), n).ok()?))).collect();
    let mut out = Vec::new();
    for (name, file) in FILES {
        let Ok(all) = GuiDat::open(&folder.join("Menu").join(file)) else { continue };
        let pages: Vec<Container> = all.containers.into_iter().flatten().collect();
        // (a few of them say enough)
        let places: Vec<(u16, u16, u16)> = pages.iter().flat_map(|c| std::iter::once((c.background, c.width, c.height)).chain(c.controls.iter().filter(|k| k.kind != 9 && k.image > 0).map(|k| (k.image, k.width, k.height)))).step_by(5).take(40).collect();
        let fits = |set: &GfxFile| places.iter().filter(|p| set.image(p.0 as usize).is_ok_and(|i| i.width.abs_diff(p.1 as u32) < 2 && i.height.abs_diff(p.2 as u32) < 2)).count();
        if let Some((number, _)) = sets.iter().max_by_key(|s| fits(&s.1))
            && let Ok(set) = GfxFile::open(&folder.join("Gfx"), *number)
        {
            out.push(Book { name, number: *number, set, pages });
        }
    }
    out
}

/// One page: its picture as large as in the game.
pub struct Page {
    pub name: String,
    pub picture: Image,
    pub texts: usize,
}

impl Book {
    pub fn pages(&self) -> Vec<Page> {
        let mut out = Vec::new();
        // (some are only pieces that lie over a page)
        for c in self.pages.iter().filter(|c| c.width == 800 && !c.controls.is_empty()) {
            let Some(mut picture) = image(&self.set, c.background) else { continue };
            for k in c.controls.iter().filter(|k| has_picture(k.kind) && k.image > 0) {
                if let Some(i) = image(&self.set, k.image) {
                    art::put(&mut picture, &i, (k.x as i32, k.y as i32));
                }
            }
            let texts = c.controls.iter().filter(|k| matches!(k.kind, 4 | 13 | 19 | 20 | 21)).count();
            out.push(Page { name: format!("{} {}", self.name, c.index), picture, texts });
        }
        out
    }

    /// For drafts of new pages: every piece these are made of, by its name, …
    pub fn pieces(&self) -> Vec<(String, Image)> {
        self.used().into_iter().filter_map(|n| Some((format!("piece-{}-{n}", self.number), image(&self.set, n)?))).collect()
    }

    /// … the same from the HD patch, twice as fine, if that lies in the folder of the game, …
    pub fn fine(&self, folder: &Path) -> Vec<(String, Image)> {
        let pak = HdFolder::find(folder).and_then(|f| f.pak(self.number, Size::Full, false, None).or_else(|_| f.pak(self.number, Size::Lite, false, None)).ok());
        let Some(pak) = pak else { return Vec::new() };
        let one = |n: u16| {
            let (small, mut p) = (image(&self.set, n)?, pak.picture(n as u32).ok()??);
            while p.width >= 4 * small.w && p.height >= 4 * small.h {
                p = p.half();
            }
            Some((format!("fine-{}-{n}", self.number), Image { w: p.width, h: p.height, rgba: p.rgba }))
        };
        self.used().into_iter().filter_map(one).collect()
    }

    /// … and where each stands, as a piece of a script.
    pub fn places(&self) -> String {
        let one = |k: &wusel_formats::guidat::Control| format!("[{},{},{},{},{},{},{},{},{},{}]", k.id, k.kind, k.x, k.y, k.width, k.height, k.image, k.pressed_image, k.font, k.text_format);
        let page = |c: &Container| format!("{}:{{bg:{},all:[{}]}}", c.index, c.background, c.controls.iter().map(one).collect::<Vec<_>>().join(","));
        let sizes: BTreeMap<u16, (u32, u32)> = self.used().into_iter().filter_map(|n| self.set.image(n as usize).ok().map(|i| (n, (i.width, i.height)))).collect();
        let sizes: Vec<String> = sizes.iter().map(|(n, (w, h))| format!("{n}:[{w},{h}]")).collect();
        format!("{}:{{set:{},sizes:{{{}}},pages:{{{}}}}}", self.name, self.number, sizes.join(","), self.pages.iter().map(page).collect::<Vec<_>>().join(",\n"))
    }

    fn used(&self) -> BTreeSet<u16> {
        let of = |c: &Container| std::iter::once(c.background).chain(c.controls.iter().flat_map(|k| [k.image, k.pressed_image])).collect::<Vec<_>>();
        // (and the board with nothing on it, for new pages)
        let plain = if self.number == 0 { vec![42, 146] } else { Vec::new() };
        self.pages.iter().flat_map(of).chain(plain).filter(|n| *n > 0).collect()
    }
}

/// Buttons, choices, pictures; the others are texts, lists and fields.
fn has_picture(kind: u8) -> bool {
    matches!(kind, 0..=3 | 6 | 13 | 16 | 17 | 18)
}
