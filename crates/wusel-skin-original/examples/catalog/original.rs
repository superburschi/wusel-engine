// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages before a match as Settlers IV itself lays them out: its files say where each picture and
//! each line of text stands. What the game writes there while it runs is not in them.

use std::path::Path;
use wusel_formats::{gfx::GfxFile, guidat::GuiDat};
use wusel_input::draw::Image;
use wusel_skin_original::art;

/// For drafts of new pages: every piece these pages are made of, and where they stand, as a script.
pub fn pieces(folder: &Path) -> Result<(Vec<(u16, Image)>, String), String> {
    let set = GfxFile::open(&folder.join("Gfx"), 0).map_err(|e| e.to_string())?;
    let all = GuiDat::open(&folder.join("Menu").join("GUISetStartscreens.DAT")).map_err(|e| e.to_string())?;
    let (mut used, mut told) = (std::collections::BTreeSet::new(), Vec::new());
    for c in all.containers.iter().flatten() {
        used.insert(c.background);
        used.extend(c.controls.iter().flat_map(|k| [k.image, k.pressed_image]));
        let one = |k: &wusel_formats::guidat::Control| format!("[{},{},{},{},{},{},{},{},{},{}]", k.id, k.kind, k.x, k.y, k.width, k.height, k.image, k.pressed_image, k.font, k.text_format);
        told.push(format!("{}:{{bg:{},all:[{}]}}", c.index, c.background, c.controls.iter().map(one).collect::<Vec<_>>().join(",")));
    }
    used.remove(&0);
    let get = |n: u16| Some((n, set.image(n as usize).ok().map(|i| Image { w: i.width, h: i.height, rgba: i.rgba })?));
    Ok((used.into_iter().filter_map(get).collect(), format!("const original = {{{}}};\n", told.join(",\n"))))
}

/// One page: its picture as large as in the game, and the places for texts (x, y, width, height).
pub struct Page {
    pub number: usize,
    pub picture: Image,
    pub texts: Vec<[u16; 4]>,
}

pub fn pages(folder: &Path) -> Result<Vec<Page>, String> {
    let set = GfxFile::open(&folder.join("Gfx"), 0).map_err(|e| e.to_string())?;
    let all = GuiDat::open(&folder.join("Menu").join("GUISetStartscreens.DAT")).map_err(|e| e.to_string())?;
    let get = |n: u16| set.image(n as usize).ok().map(|i| Image { w: i.width, h: i.height, rgba: i.rgba });
    let mut out = Vec::new();
    // (some are only pieces that lie over a page)
    for (number, c) in all.containers.iter().enumerate().filter_map(|(n, c)| Some((n, c.as_ref()?))).filter(|(_, c)| c.width == 800 && !c.controls.is_empty()) {
        let Some(mut picture) = get(c.background) else { continue };
        let mut texts = Vec::new();
        for k in &c.controls {
            // buttons, choices, pictures; the others are texts, lists and fields
            let has_picture = matches!(k.kind, 0..=3 | 6 | 13 | 16 | 17 | 18) && k.image > 0;
            if let Some(i) = get(k.image).filter(|_| has_picture) {
                art::put(&mut picture, &i, (k.x as i32, k.y as i32));
            }
            if matches!(k.kind, 4 | 13 | 19 | 20 | 21) {
                texts.push([k.x, k.y, k.width, k.height]);
            }
        }
        out.push(Page { number, picture, texts });
    }
    Ok(out)
}
