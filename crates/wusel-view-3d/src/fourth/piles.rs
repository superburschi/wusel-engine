// SPDX-License-Identifier: GPL-3.0-or-later

//! How goods lie on their piles. There every pile has a place for itself and is broad and low, with up to eight
//! of one kind: casks side by side, trunks in layers, bars crosswise.

use std::f32::consts::{FRAC_PI_2, PI};

use wusel_gpu3d::Place;

use crate::terms::Ware;

/// How those of one kind lie.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// They stand together: three, two and three
    Herd,
    /// Five below and the others on top of them
    Heap,
    /// Long ones in layers, each layer in the gaps of the one below
    Trunks,
    /// Layers of flat ones
    Layers,
    /// Two and two, crosswise
    Cross,
    /// One beside the other, every second the other way round
    Row,
}

/// How they lie, and how large each is there.
fn way(ware: Ware) -> (Way, f32) {
    use Way::*;
    match ware {
        Ware::Wood => (Trunks, 1.3),
        Ware::Boards => (Layers, 1.3),
        Ware::Stones => (Heap, 1.5),
        Ware::GoldBar | Ware::Iron => (Cross, 1.8),
        Ware::Gunpowder => (Heap, 1.5),
        Ware::Flour => (Heap, 1.5),
        Ware::Bread | Ware::Meat => (Heap, 1.5),
        Ware::Fish => (Row, 1.5),
        Ware::Sword | Ware::Saw => (Row, 1.5),
        Ware::Axe | Ware::PickAxe | Ware::Hammer => (Row, 2.0),
        Ware::ExplosiveArrow => (Row, 1.4),
        Ware::Shovel | Ware::Scythe | Ware::BattleAxe | Ware::Longbow | Ware::Bow => (Row, 1.2),
        Ware::Blowgun | Ware::RodAndLine => (Row, 1.0),
        Ware::Pig => (Herd, 1.1),
        Ware::Sheep | Ware::Goat => (Herd, 1.2),
        _ => (Herd, 1.3),
    }
}

/// How often one of so many that stand in rows of three, two and three is to the side, and to the south.
const ROWS: [[f32; 2]; 8] = [[0.0, 0.0], [-0.5, 1.0], [0.5, 1.0], [-0.5, -1.0], [0.5, -1.0], [1.0, 0.0], [-1.0, 0.0], [1.5, 1.0]];

/// Where one of a pile is, of which `ends` are the lowest and the highest corner of its model: as if the pile
/// were around the middle of the world and the ground were flat.
pub fn place(ware: Ware, number: usize, [low, high]: [[f32; 3]; 2]) -> Place {
    let (way, size) = way(ware);
    let [mut wide, tall, mut long] = [0, 1, 2].map(|i| (high[i] - low[i]) * size);
    // (what is long lies along one way, whichever way the model has it)
    let along = if wide > long { FRAC_PI_2 } else { 0.0 };
    if way != Way::Herd && wide > long {
        (wide, long) = (long, wide);
    }
    let odd = number % 2 == 1;
    let (at, turn) = match way {
        Way::Herd => {
            let [x, z] = ROWS[number % ROWS.len()];
            let up = (number / ROWS.len()) as f32 * tall;
            // (nobody puts them down all alike)
            ([x * wide * 0.95, up, z * long * 0.85], ((number * 5 + 2) % 7) as f32 * 0.08 - 0.24)
        }
        Way::Heap => {
            const BELOW: [[f32; 2]; 5] = [[-0.5, 0.45], [0.5, 0.45], [0.0, -0.45], [1.0, -0.45], [-1.0, -0.45]];
            const ABOVE: [[f32; 2]; 3] = [[-0.5, -0.1], [0.5, -0.1], [0.0, 0.5]];
            let (which, layer) = (number % 8, (number / 8) as f32 * 1.7);
            match which.checked_sub(BELOW.len()) {
                None => ([BELOW[which][0] * wide, layer * tall, BELOW[which][1] * long], if odd { 0.12 } else { -0.1 }),
                Some(n) => ([ABOVE[n][0] * wide, (layer + 0.8) * tall, ABOVE[n][1] * long], if odd { 0.2 } else { -0.15 }),
            }
        }
        Way::Trunks => {
            // Four, three and one, or how many there are of them
            let (first, layer) = [(0, 0), (4, 1), (7, 2)].into_iter().rfind(|(first, _)| number % 8 >= *first).unwrap_or((0, 0));
            let across = (number % 8 - first) as f32 - 1.5 + 0.5 * layer as f32;
            let up = (layer as f32 + (number / 8) as f32 * 3.0) * tall * 0.8;
            ([across * wide, up, 0.0], along)
        }
        Way::Layers => {
            let across = (number % 3) as f32 - 1.0;
            ([across * wide * 1.05, (number / 3) as f32 * tall, 0.0], along + if number / 3 % 2 == 1 { 0.06 } else { 0.0 })
        }
        Way::Cross => {
            let aside = if odd { long * 0.28 } else { -long * 0.28 };
            let up = (number / 2) as f32 * tall;
            if number / 2 % 2 == 0 { ([aside, up, 0.0], along) } else { ([0.0, up, aside], along + FRAC_PI_2) }
        }
        Way::Row => {
            // From the middle to both sides, the ones beyond eight on top
            let (which, layer) = (number % 8, (number / 8) as f32);
            let step = (wide * 0.7).clamp(0.22, 0.45);
            let side = (which as f32 / 2.0).ceil() * if odd { 1.0 } else { -1.0 };
            ([side * step, layer * tall, 0.0], along + if odd { PI } else { 0.0 })
        }
    };
    let mut place = Place::new([0.0; 3], turn, size);
    // (a model may have its middle anywhere)
    let [x, _, z] = place.on([0, 1, 2].map(|i| (low[i] + high[i]) / 2.0));
    place.at = [at[0] - x, at[1] - low[1] * size, at[2] - z];
    place
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The middle of one and how high it is, with a model that is off its middle.
    fn one(ware: Ware, number: usize) -> [f32; 3] {
        let ends = [[0.0, -0.5, 0.0], [0.4, 0.0, 1.0]];
        let place = place(ware, number, ends);
        let [x, _, z] = place.on([0.2, 0.0, 0.5]);
        [x, place.on([0.0, -0.5, 0.0])[1], z]
    }

    #[test]
    fn piles_are_low_and_none_lies_in_another() {
        for ware in Ware::ALL.iter().copied() {
            let all: Vec<_> = (0..8).map(|n| one(ware, n)).collect();
            assert!(all[0][1].abs() < 1e-4, "{} floats", ware.name());
            assert!(all.iter().all(|at| at[1] < 3.0 && at[0].hypot(at[2]) < 3.0), "{}: {all:?}", ware.name());
            for (i, a) in all.iter().enumerate() {
                let near = all[..i].iter().any(|b| (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f32>() < 0.15);
                assert!(!near, "{}: number {i} is in another", ware.name());
            }
        }
    }
}
