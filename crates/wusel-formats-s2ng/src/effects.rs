// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke, fire and dust (`.pfx`).

use std::sync::Arc;

use wusel_model::effect::{Curve, Lit, Spread};
use wusel_model::{Effect, Picture};

use crate::{Data, Error, Result, u32_at};

/// All effects are cut out of this picture.
const PICTURE: &str = "gfx/particles_texture.tga";

struct Words<'a> {
    file: &'a [u8],
    at: usize,
}

impl Words<'_> {
    fn number(&mut self) -> Result<u32> {
        let number = u32_at(self.file, self.at).ok_or(Error::Damaged("an effect ends too soon"))?;
        self.at += 4;
        Ok(number)
    }

    fn part(&mut self) -> Result<f32> {
        let part = f32::from_bits(self.number()?);
        if part.is_finite() { Ok(part) } else { Err(Error::Damaged("an effect with odd numbers")) }
    }

    fn parts<const N: usize>(&mut self) -> Result<[f32; N]> {
        let mut parts = [0.0; N];
        for part in &mut parts {
            *part = self.part()?;
        }
        Ok(parts)
    }

    fn both(&mut self) -> Result<Spread<f32>> {
        Ok(Spread { middle: self.part()?, off: self.part()? })
    }

    /// A place or a way. The game's z goes to the north.
    fn way(&mut self) -> Result<Spread<[f32; 3]>> {
        let ([x, y, z], off) = (self.parts()?, self.parts()?);
        Ok(Spread { middle: [x, y, -z], off })
    }

    fn text(&mut self) -> Result<String> {
        let long = self.number()? as usize;
        let text = self.at.checked_add(long).and_then(|end| self.file.get(self.at..end));
        let text = text.ok_or(Error::Damaged("an effect ends too soon"))?;
        self.at += long;
        Ok(String::from_utf8_lossy(text).into_owned())
    }

    fn curve(&mut self) -> Result<Curve> {
        Ok(match self.number()? {
            0 => Curve([self.part()?, 0.0, 0.0, 0.0]),
            1 => Curve::line(self.part()?, self.part()?),
            2 => Curve::eased(self.part()?, self.part()?),
            // From the first of four numbers to the third
            3 => {
                let [a, b, c, d] = self.parts()?;
                let k = d - c - b + a;
                Curve([a, c - b, b - a - k, k])
            }
            _ => return Err(Error::Damaged("an effect with an unknown curve")),
        })
    }
}

/// An effect from its file.
pub fn parse(name: &str, file: &[u8]) -> Result<Effect> {
    let mut words = Words { file, at: 0 };
    if words.text()? != "0002" {
        return Err(Error::Damaged("no effect"));
    }
    words.text()?;
    let once = words.number()? != 0;
    let (place, speed) = (words.way()?, words.way()?);
    let (size, life, gap) = (words.both()?, words.both()?, words.both()?);
    let colour = Spread { middle: words.parts()?, off: words.parts()? };
    let kind = words.text()?;
    let picture = words.parts()?;
    let frames = if kind == "TexAnim" { words.number()? } else { 1 };
    let many = words.number()?;
    words.text()?;
    let [faster, larger, brighter, denser] = [words.curve()?, words.curve()?, words.curve()?, words.curve()?];
    let lit = match words.number()? {
        1 => Lit::Ball,
        2 => Lit::Cloud,
        3 => Lit::Glow,
        _ => Lit::Flat,
    };
    let name = name.to_owned();
    let lies = kind == "GroundDecal";
    Ok(Effect { name, many, once, place, speed, size, life, gap, colour, picture, frames, faster, larger, brighter, denser, lit, lies })
}

impl Data {
    /// The names of all of them, in small letters.
    pub fn effects(&self) -> Vec<String> {
        let name = |file: &str| Some(file.to_lowercase().strip_prefix("scripts/effects/")?.strip_suffix(".pfx")?.to_owned());
        let mut names: Vec<String> = self.names().into_iter().filter_map(name).collect();
        names.sort();
        names
    }

    /// The picture all of them are cut out of. Sparkles are only colour in there: clear everywhere, as light is just
    /// added. They get the whole of it, or nobody would see them.
    pub fn puffs(&self, all: &[Effect]) -> Result<Arc<Picture>> {
        self.painted(PICTURE, " lights", |picture| {
            let (wide, high) = (picture.width as usize, picture.height as usize);
            for effect in all.iter().filter(|e| e.lit == Lit::Glow) {
                let [left, upper, right, lower] = effect.picture;
                let spot = |at: f32, side: usize| ((at * side as f32) as usize).min(side);
                let rows = spot(upper, high)..spot(lower, high);
                let columns = spot(left, wide)..spot(left + (right - left) * effect.frames as f32, wide);
                let pixels = || rows.clone().flat_map(|y| columns.clone().map(move |x| (y * wide + x) * 4 + 3));
                if pixels().all(|i| picture.rgba[i] == 0) {
                    pixels().for_each(|i| picture.rgba[i] = 255);
                    picture.packed = None;
                }
            }
        })
    }

    /// `WhiteSmoke`, `Fire` …
    pub fn effect(&self, name: &str) -> Result<Effect> {
        parse(name, &self.read(&format!("scripts/effects/{}.pfx", name.to_lowercase()))?)
    }
}
