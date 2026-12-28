// SPDX-License-Identifier: GPL-3.0-or-later

//! Castles of Settlers IV are put together from pieces.

use wusel_formats::gamedata::Patch;
use wusel_game::ids::house;

/// The picture a finished castle is built on: its body without the three towers, which the
/// file lists as pieces of their own and which come on top. `None`: the whole picture is the
/// one to draw (every other house, and the Trojans' castle: no towers are listed for it, and
/// the body in its set is a Roman one). With the whole picture under them the towers of the
/// Romans throw a shadow the original does not have.
pub(super) fn body(kind: i32, pieces: &[Patch], first: usize) -> Option<usize> {
    /// The body and the first tower in a castle's row of pictures.
    const BODY: usize = 3;
    const TOWER: usize = 4;
    let tower = i32::try_from(first + TOWER).ok()?;
    let castle = kind == house::CASTLE && pieces.iter().any(|p| p.job == tower);
    castle.then_some(first + BODY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn towers_of_their_own_stand_on_the_body() {
        let pieces = |jobs: &[i32]| -> Vec<Patch> {
            let piece = |&job| Patch { job, kind: 0, ticks: 0, slot: 0, sound: 0, sound_frame: 0, sound_random: 0 };
            jobs.iter().map(piece).collect()
        };
        assert_eq!(body(house::CASTLE, &pieces(&[174, 176, 178, 172]), 170), Some(173));
        // the Trojans' has only front walls in its list
        assert_eq!(body(house::CASTLE, &pieces(&[172, 175, 177, 179, 180]), 170), None);
        assert_eq!(body(house::MILITARY, &pieces(&[174]), 170), None);
    }
}
