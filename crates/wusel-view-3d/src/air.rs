// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke, fire, dust and signs in the air, on the card.

use anyhow::Result;
use wusel_gpu::gpu::Gpu;
use wusel_gpu3d::{Renderer, Smoke};

use crate::set::Sets;
use crate::terms::Puff;

pub struct Air {
    pub smoke: Smoke,
    /// Of the effects, in the order of their numbers
    names: Vec<String>,
    puffs: Vec<Option<usize>>,
}

impl Air {
    /// Those of the first set that has any. What the others have at their houses isn't seen.
    pub fn new(gpu: &Gpu, renderer: &Renderer, sets: &Sets) -> Result<Option<Air>> {
        for set in sets.iter() {
            let Some((picture, effects)) = set.effects()? else { continue };
            let names: Vec<String> = effects.iter().map(|e| e.name.to_lowercase()).collect();
            let number = |name: &str| names.iter().position(|n| *n == name);
            let puffs = Puff::ALL.iter().map(|puff| number(set.puff(*puff)?)).collect();
            return Ok(Some(Air { smoke: Smoke::new(gpu, renderer, &picture, &effects), puffs, names }));
        }
        Ok(None)
    }

    pub fn number(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n.eq_ignore_ascii_case(name))
    }

    pub fn puff(&self, puff: Puff) -> Option<usize> {
        self.puffs[puff as usize]
    }
}
