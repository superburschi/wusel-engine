// SPDX-License-Identifier: GPL-3.0-or-later

//! Our own menus for the games: all of them work in the same way and have the same sizes, and each game
//! gives them its colours and what they are made of. Nothing in them is cut out of a game's files
//! but its name, which stands above the entries of the start page.

use crate::{
    Keep,
    calm::{Calm, DUSK},
    stuff::{self, CALM, Glass, Hue, Made, Mood, Rim, Stuff, mix, plate},
};
use std::{borrow::Cow, fmt::Write, path::Path};
use wusel_input::draw::Image;
use wusel_match::GameId;
use wusel_menu::usual::front;
use wusel_ui::{
    node::{Node, id},
    page::Page,
    screen::Room,
    theme::{MEASURES, Theme},
};

/// So large is the ground of a page before it begins again, in pixels.
const PAGE: (u32, u32) = (1344, 832);

/// The one button a page is about, from its top to its bottom: red, and golden where all others are red.
fn main(game: GameId) -> (u32, u32) {
    if game == GameId::S1 { (0xa8_74_1e, 0x7c_50_0e) } else { (0xb0_33_2a, 0x86_1f_17) }
}

/// Colours as they are written in a theme. Everything is dark, so that what somebody can press is seen at once.
struct Coat {
    /// What the pages stand on: from its dark to its light places.
    board: (Made, u32, u32),
    /// A button, at its top and at its bottom.
    button: (u32, u32),
    /// The metal around all of it: light, middle, dark.
    metal: [u32; 3],
    ink: u32,
    note: u32,
    title: u32,
}

fn coat(game: GameId) -> Coat {
    let (board, button, metal, note) = match game {
        GameId::S1 => ((Made::Wood(4), 0x20_0b_08, 0x36_15_10), (0xa0_2c_22, 0x72_1a_13), [0xe0_b0_6a, 0x9c_70_38, 0x2c_12_09], 0xec_cc_b0),
        GameId::S2 => ((Made::Wood(4), 0x24_12_06, 0x3a_20_0c), (0xb8_5a_16, 0x8c_3e_0b), [0xec_c0_72, 0xa4_7c_3c, 0x2e_18_08], 0xea_d3_b0),
        GameId::S3 => ((Made::Wood(4), 0x0a_13_2c, 0x15_24_4c), (0x3a_61_ae, 0x23_43_86), [0xe0_b8_4e, 0xa4_82_30, 0x2b_20_0a], 0xc4_d2_f2),
        GameId::S4 => ((Made::Wood(4), 0x08_20_0e, 0x13_38_1c), (0x2c_76_38, 0x1a_52_25), [0xdc_c6_7c, 0x9a_86_48, 0x14_22_10], 0xcc_dc_c4),
        GameId::Wl => ((Made::Wood(5), 0x1e_13_0d, 0x32_21_17), (0x86_60_40, 0x5c_3f_28), [0xc9_a9_7b, 0x8a_68_44, 0x1c_11_0a], 0xdc_c8_a8),
    };
    Coat { board, button, metal, ink: 0xff_f6_de, note, title: 0xf3_cf_72 }
}

fn hue(c: u32) -> Hue {
    [16, 8, 0].map(|s| (c >> s & 255) as f32)
}

/// Its theme: the sizes, what all share, and its own colours.
pub fn theme(game: GameId) -> String {
    let c = coat(game);
    let mut t = [MEASURES, include_str!("coat.theme")].concat();
    let edges = format!("edges = {}", stuff::EDGE);
    // plate, and its pictures (as it is, with the focus, chosen, pressed)
    for (name, of) in [
        ("panel", ["panel", "", "", ""]),
        ("bar", ["panel", "", "", ""]),
        ("sheet", ["panel", "", "", ""]),
        ("button", ["button", "button-lit", "button-lit", "button-down"]),
        ("main", ["main", "main-lit", "main-down", "main-down"]),
        // (what somebody chooses from is dark, and what is chosen looks like a button)
        ("tab", ["dark", "dark-lit", "button", "button-down"]),
        ("key", ["button", "button-lit", "button-lit", "button-down"]),
        ("card", ["field", "field-lit", "button", "field"]),
        ("row", ["field", "field-lit", "button", "field"]),
        ("field", ["field", "field-lit", "field-lit", "field"]),
        ("look.dark", ["dark", "dark-lit", "button", "button-down"]),
    ] {
        for (state, picture) in ["", "_focus", "_chosen", "_down"].iter().zip(of).filter(|p| !p.1.is_empty()) {
            _ = writeln!(t, "{name}.picture{state} = coat.{picture}");
        }
        _ = writeln!(t, "{name}.{edges}\n{name}.edge_scale = {}\n{name}.shadow = 0", stuff::SCALE);
        // (the others go from light to dark and are stretched)
        if ["panel", "bar", "sheet", "card", "row", "field"].contains(&name) {
            _ = writeln!(t, "{name}.repeat = both");
        }
    }
    for name in ["panel", "sheet"] {
        _ = writeln!(t, "{name}.wide = coat.page\n{name}.wide_dusk = {DUSK}");
    }
    for name in ["panel", "bar", "sheet", "button", "main", "tab", "key", "card", "row", "field", "quiet", "strip", "bubble", "page"] {
        _ = writeln!(t, "{name}.ink = {:06x}\n{name}.note = {:06x}", c.ink, if ["button", "main", "tab", "key"].contains(&name) { c.ink } else { c.note });
    }
    _ = writeln!(t, "chosen.fill = none\nchosen.ink = {:06x}\nchosen.note = {:06x}", c.ink, c.ink);
    _ = writeln!(t, "accent = {0:06x}\nring_color = {0:06x}", c.title);
    _ = writeln!(t, "bubble.fill = {:06x}f4\nbubble.line_color = {:06x}\nlook.switch.line_color = {1:06x}\nlook.switch.ink = {:06x}", c.board.1, c.metal[1], c.ink);
    let line = mix(hue(c.board.1), hue(c.metal[0]), 0.35).map(|v| v as u32);
    _ = writeln!(t, "look.rule.fill = {0:02x}{1:02x}{2:02x}\nlook.rule.fill2 = {0:02x}{1:02x}{2:02x}", line[0], line[1], line[2]);
    for name in ["small", "version", "name", "dark"] {
        _ = writeln!(t, "look.{name}.ink = {:06x}\nlook.{name}.note = {0:06x}", c.ink);
    }
    _ = writeln!(t, "groove.fill = {:06x}\nlevel.fill = {:06x}\nknob.fill = {:06x}\nknob.line_color = {:06x}", c.metal[2], c.button.0, c.metal[0], c.metal[2]);
    _ = writeln!(t, "groove.line = 2\ngroove.line_color = {:06x}\ngrip.fill = {:06x}\ngrip.fill2 = {0:06x}", c.metal[1], c.metal[0]);
    t
}

pub fn fonts() -> Vec<(String, Cow<'static, [u8]>)> {
    vec![
        ("coat-names".into(), Cow::Borrowed(include_bytes!("../../wusel-skin-stone/assets/AlegreyaSC-ExtraBold.ttf"))),
        ("coat-text".into(), Cow::Borrowed(include_bytes!("../../wusel-skin-village/assets/AlegreyaSans-Medium.ttf"))),
        ("coat-strong".into(), Cow::Borrowed(include_bytes!("../../wusel-skin-village/assets/AlegreyaSans-Bold.ttf"))),
    ]
}

/// What a large page stands on, with its frame: [`stuff::EDGE`] pixels at each side, each of them
/// [`stuff::SCALE`] units. Between them it goes on in itself.
pub fn ground(game: GameId) -> Image {
    let c = coat(game);
    let seed = seed(game);
    // (boards make a pattern where they begin again: a page is of one piece)
    let stuff = Stuff::new(&Made::Wood(0), hue(c.board.1), hue(c.board.2), seed);
    stuff::framed(&stuff.calm(PAGE, Calm { endless: true, seen: 0.75, bright: 0.9 }, seed), DUSK)
}

fn seed(game: GameId) -> u32 {
    game as u32 * 100 + 7
}

/// `folder`: where the game is, for its name. `fine`: as [`crate::Original::fine`].
pub fn pictures(game: GameId, folder: &Path, language: &str, keep: Keep) -> Vec<(String, Image)> {
    let c = coat(game);
    let seed = seed(game);
    let light = hue(c.metal[0]);
    let board = Stuff::new(&c.board.0, hue(c.board.1), hue(c.board.2), seed);
    // lists and fields are cut into the page
    let field = Stuff::new(&Made::Stone(0.3), hue(c.board.1).map(|v| v * 0.52), hue(c.board.1).map(|v| v * 0.66), seed + 80);
    let thin = |t: f32| {
        let line = mix(hue(c.board.1), light, t);
        Rim { light: line, middle: line, dark: hue(c.board.1).map(|v| v * 0.4), wide: 1.6, round: 3.5, nails: false }
    };
    let mut all: Vec<(String, Image)> = [
        ("field", &field, thin(0.3), Mood { sunk: true, ..CALM }),
        ("field-lit", &field, thin(1.0), Mood { bright: 1.5, sunk: true }),
    ]
    .into_iter()
    .map(|(name, of, rim, mood)| (format!("coat.{name}"), plate(of, &rim, mood)))
    .collect();
    all.push(("coat.panel".into(), stuff::framed(&board, 0.0)));
    let solid = |(top, bottom): (u32, u32), by: f32| -> (Glass, Glass) { ((hue(top).map(|v| v * by), 1.0), (hue(bottom).map(|v| v * by), 1.0)) };
    let glass = |v: f32, much: f32| -> (Glass, Glass) { (([v, v * 0.92, v * 0.8], much), ([0.0; 3], much + 0.1)) };
    let main = main(game);
    let quiet = (mix(hue(c.board.1), light, 0.6), 1.0);
    for (name, of, line, nails) in [
        ("button", solid(c.button, 1.0), (light, 1.0), true),
        ("button-lit", solid(c.button, 1.28), (mix(light, [255.0; 3], 0.5), 1.0), true),
        ("button-down", solid((c.button.1, c.button.0), 0.8), (light, 1.0), true),
        ("main", solid(main, 1.0), (light, 1.0), true),
        ("main-lit", solid(main, 1.25), (mix(light, [255.0; 3], 0.5), 1.0), true),
        ("main-down", solid((main.1, main.0), 0.85), (light, 1.0), true),
        ("dark", glass(14.0, 0.6), quiet, false),
        ("dark-lit", glass(60.0, 0.8), (light, 1.0), false),
    ] {
        all.push((format!("coat.{name}"), stuff::button(of, line, nails)));
    }
    all.push(("coat.shade".into(), stuff::shade()));
    let (w, h, rgba) = wusel_ui::files::decode(include_bytes!("../../wusel-menu/signs/wusel.webp")).unwrap_or_default();
    all.push(("coat.sign".into(), Image { w, h, rgba }));
    all.push(("coat.page".into(), ground(game)));
    // (Widelands has a large one)
    let name = crate::names::of(game, folder, language, keep).inspect_err(|e| log::info!("no name of {game:?} for our menu: {e}")).ok();
    all.extend(name.or_else(|| crate::logo(game, folder, language, false)).map(|i| ("coat.logo".into(), i)));
    all
}

/// Every page but the first stands as in our other looks, and so does the first of Wusel where it is
/// plain.
pub fn arrange(page: &Page, room: &Room, theme: &Theme, named: bool) -> Option<Node> {
    (&*page.kind == "start").then(|| front::arrange(page, room, theme, named.then(|| id("coat.logo")), Some(id("coat.sign"))))
}

/// What is seen until the match behind the pages is there, and without one.
pub fn dark(game: GameId) -> [u8; 3] {
    let c = coat(game);
    mix(hue(c.board.1), hue(c.board.2), 0.4).map(|v| v as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GAMES;

    #[test]
    fn their_themes_can_be_read() {
        for game in GAMES {
            Theme::default().read(&theme(game)).unwrap();
        }
    }

    /// Whatever stands on one of the plates can be read.
    #[test]
    fn letters_differ_from_what_they_stand_on() {
        let light = |c: Hue| {
            let of = |v: f32| if v / 255.0 <= 0.04045 { v / 255.0 / 12.92 } else { ((v / 255.0 + 0.055) / 1.055).powf(2.4) };
            0.2126 * of(c[0]) + 0.7152 * of(c[1]) + 0.0722 * of(c[2])
        };
        for game in GAMES {
            let c = coat(game);
            let all = pictures(game, Path::new(""), "en", false);
            for (name, i) in &all {
                // (what is smaller than its rims has nothing written on it, and of glass there is only a rim)
                if name.ends_with("-lit") && name.contains("button") || i.w <= 80 || i.h <= 80 || ["coat.shade", "coat.sign", "coat.logo"].contains(&&**name) {
                    continue;
                }
                let (mut sum, mut n) = ([0.0; 3], 0.0);
                for y in 40..i.h - 40 {
                    for x in 40..i.w - 40 {
                        let p = &i.rgba[((y * i.w + x) * 4) as usize..];
                        sum = [0, 1, 2].map(|k| sum[k] + f32::from(p[k]));
                        n += 1.0;
                    }
                }
                let ground = light(sum.map(|v| v / n));
                for ink in [c.ink, if name.contains("panel") || name.contains("page") { c.note } else { c.ink }] {
                    let contrast = (light(hue(ink)) + 0.05) / (ground + 0.05);
                    // (what lies under the pointer is lighter, and its letters are large)
                    let least = if name.ends_with("-lit") { 3.0 } else { 4.5 };
                    assert!(contrast >= least, "{game:?} {name}: {contrast:.1}");
                }
            }
        }
    }
}
