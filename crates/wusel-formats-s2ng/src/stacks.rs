// SPDX-License-Identifier: GPL-3.0-or-later

//! How wares are piled up beside a flag: each kind on a heap of its own, up to six heaps around it.

use crate::lists::{all, parse, text};
use crate::{Data, Error, Result};

/// So many heaps are around a flag, and so many wares on each.
pub const HEAPS: usize = 6;

pub struct Stacks {
    /// Between the flag and the heaps
    apart: f32,
    /// Where the first, the second … ware lies, times its own size: beside, above, further out
    layouts: Vec<Vec<[f32; 3]>>,
    /// Which wares are piled up how; all others as in the first way
    wares: Vec<(String, usize)>,
}

impl Stacks {
    pub fn read(data: &Data) -> Result<Stacks> {
        let list = text(data, "settings/items.xml")?;
        let list = parse(&list)?;
        let of = all(list.root(), "StackLayouts").next().ok_or(Error::Damaged("no stacks"))?;
        let (mut layouts, mut wares) = (Vec::new(), Vec::new());
        for node in all(of, "Layout") {
            let place = |i: usize| {
                let mut numbers = node.attribute(&format!("offset{i}")[..])?.split_whitespace().map_while(|n| n.parse().ok());
                Some([numbers.next()?, numbers.next()?, numbers.next()?])
            };
            wares.extend((0..).map_while(|i| node.attribute(&format!("good{i}")[..])).map(|g| (g.trim().to_owned(), layouts.len())));
            layouts.push((0..).map_while(place).collect::<Vec<_>>());
        }
        if layouts.iter().any(Vec::is_empty) || layouts.is_empty() {
            return Err(Error::Damaged("stacks of nothing"));
        }
        Ok(Stacks { apart: of.attribute("distance").and_then(|d| d.trim().parse().ok()).unwrap_or(0.5), layouts, wares })
    }

    /// Where a ware lies: which one of its heap, which heap, and its own box (lowest and highest
    /// corner). From the flag, and how far it is turned; clockwise as all is.
    pub fn place(&self, ware: &str, number: usize, heap: usize, [low, high]: [[f32; 3]; 2]) -> ([f32; 3], f32) {
        let layout = &self.layouts[self.wares.iter().find(|w| w.0.eq_ignore_ascii_case(ware)).map_or(0, |w| w.1)];
        // (more than there is room for lie on top of the others)
        let above = (number / layout.len()) as f32 * (1.0 + layout.iter().map(|o| o[1]).fold(0.0, f32::max));
        let offset = layout[number % layout.len()];
        let size: [f32; 3] = std::array::from_fn(|i| high[i] - low[i]);
        let [beside, up, out] = [offset[0] * size[0], (offset[1] + above) * size[1], offset[2] * size[2] + size[2] + self.apart];
        let turn = heap as f32 * std::f32::consts::TAU / HEAPS as f32;
        let (s, c) = turn.sin_cos();
        ([beside * c - out * s, up, beside * s + out * c], turn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heaps_stand_around_the_flag() {
        let layouts = vec![vec![[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0], [0.0, 1.0, 0.0]], vec![[0.0, 0.0, -1.0], [0.0, 0.0, 1.0]]];
        let stacks = Stacks { apart: 0.5, layouts, wares: vec![("Wood".into(), 0), ("Water".into(), 1)] };
        let size = [[-1.0, 0.0, -0.25], [1.0, 0.5, 0.25]];
        assert_eq!(stacks.place("wood", 0, 0, size), ([-1.0, 0.0, 1.0], 0.0));
        assert_eq!(stacks.place("wood", 2, 0, size), ([0.0, 0.5, 1.0], 0.0));
        // The fourth lies on the third
        assert_eq!(stacks.place("Wood", 3, 0, size).0, [-1.0, 1.0, 1.0]);
        assert_eq!(stacks.place("Water", 1, 0, size).0, [0.0, 0.0, 1.5]);
        // The heap on the other side
        let (at, turn) = stacks.place("Fish", 0, 3, size);
        assert!((at[0] - 1.0).abs() < 1e-5 && (at[2] + 1.0).abs() < 1e-5 && (turn - std::f32::consts::PI).abs() < 1e-5, "{at:?}");
    }
}
