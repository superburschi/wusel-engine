// SPDX-License-Identifier: GPL-3.0-or-later

//! The brown stone below the side panel, on screens higher than the original knew. The game has it only in
//! two narrow strips, and one of them again and again is a pattern that everybody sees. So a large piece
//! is put together from many small ones of both: each is chosen so that it goes well with those that lie
//! there already, and laid with a ragged edge where the two differ least.

/// How large a piece is, and how much of it lies on its neighbours.
const PIECE: usize = 26;
const SHARED: usize = 8;
/// So many are tried for each place.
const TRIES: usize = 60;
/// What was just laid does not come again before so many others: the smoothest ones go well with
/// everything. Two are the same if they begin so close to each other.
const APART: usize = 22;
const SAME: usize = 8;

/// Some stone: colours, row by row.
pub(super) struct Stone {
    pub wide: usize,
    pub rows: Vec<[u8; 3]>,
}

impl Stone {
    fn high(&self) -> usize {
        self.rows.len() / self.wide.max(1)
    }

    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        self.rows[y * self.wide + x]
    }
}

/// How different two colours are.
fn far(a: [u8; 3], b: [u8; 3]) -> u32 {
    a.iter().zip(b).map(|(a, b)| u32::from(a.abs_diff(b)).pow(2)).sum()
}

/// The way from one end of a strip to the other, a step across at most, on which it costs least: where it
/// is in each of the `long` lines. `cost`: line, place across.
fn way(long: usize, cost: impl Fn(usize, usize) -> u32) -> Vec<usize> {
    let mut sums = vec![[0u32; SHARED]; long];
    for line in 0..long {
        for x in 0..SHARED {
            let before = if line == 0 { 0 } else { (x.saturating_sub(1)..=(x + 1).min(SHARED - 1)).map(|p| sums[line - 1][p]).min().unwrap_or(0) };
            sums[line][x] = before + cost(line, x);
        }
    }
    let mut out = vec![0; long];
    let mut around = 0..=SHARED - 1;
    for line in (0..long).rev() {
        let x = around.clone().min_by_key(|x| sums[line][*x]).unwrap_or(0);
        out[line] = x;
        around = x.saturating_sub(1)..=(x + 1).min(SHARED - 1);
    }
    out
}

/// So much stone from these pieces, always the same for the same `other`.
pub(super) fn quilt(from: &[Stone], wide: usize, high: usize, other: u32) -> Stone {
    let from: Vec<&Stone> = from.iter().filter(|s| s.wide >= PIECE && s.high() >= PIECE).collect();
    let mut out = Stone { wide, rows: vec![[0; 3]; wide * high] };
    if from.is_empty() {
        return out;
    }
    let mut dice: u32 = 0x2F6E_2B1 ^ (other << 16);
    let mut throw = |sides: usize| {
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (dice >> 12) as usize % sides.max(1)
    };
    let step = PIECE - SHARED;
    let mut laid: Vec<(usize, usize)> = Vec::new();
    for top in (0..high).step_by(step) {
        for left in (0..wide).step_by(step) {
            let (w, h) = (PIECE.min(wide - left), PIECE.min(high - top));
            // (what lies there already: at the left and above)
            let (beside, above) = (left > 0, top > 0);
            let mut best: Option<(u32, usize, usize, usize)> = None;
            for _ in 0..TRIES {
                let n = throw(from.len());
                let (x0, y0) = (throw(from[n].wide - PIECE + 1), throw(from[n].high() - PIECE + 1));
                let again = laid.iter().rev().take(APART).any(|l| l.0 == n && l.1.abs_diff(x0) < SAME);
                // (only if there is no other)
                let mut cost = if again { u32::MAX / 2 } else { 0 };
                for y in 0..h {
                    // (what cannot be the best any more is not looked at to its end)
                    if best.is_some_and(|b| cost >= b.0) {
                        break;
                    }
                    let across = if above && y < SHARED { w } else if beside { w.min(SHARED) } else { break };
                    let there = &out.rows[(top + y) * wide + left..][..across];
                    let new = &from[n].rows[(y0 + y) * from[n].wide + x0..][..across];
                    cost = cost.saturating_add(there.iter().zip(new).map(|(a, b)| far(*a, *b) / 16).sum());
                }
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, n, x0, y0));
                }
            }
            let Some((_, n, x0, y0)) = best else { continue };
            laid.push((n, x0));
            let new = |x: usize, y: usize| from[n].at(x0 + x, y0 + y);
            let differs = |x: usize, y: usize| if x < w && y < h { far(out.at(left + x, top + y), new(x, y)) } else { 0 };
            let across = beside.then(|| way(h, |y, x| differs(x, y)));
            let down = above.then(|| way(w, |x, y| differs(x, y)));
            let mut lay = Vec::new();
            for y in 0..h {
                for x in 0..w {
                    let old = across.as_ref().is_some_and(|a| x < a[y]) || down.as_ref().is_some_and(|d| y < d[x]);
                    if !old {
                        lay.push(((top + y) * wide + left + x, new(x, y)));
                    }
                }
            }
            lay.into_iter().for_each(|(i, c)| out.rows[i] = c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Some stone that is nowhere the same.
    fn some(wide: usize, high: usize, seed: u32) -> Stone {
        let grain = |i: usize| ((i as u32).wrapping_mul(2_654_435_761) ^ seed).wrapping_mul(40_503) >> 24;
        Stone { wide, rows: (0..wide * high).map(|i| { let v = 60 + (grain(i) % 60) as u8; [v, v / 2 + 20, v / 3] }).collect() }
    }

    #[test]
    fn a_large_piece_from_small_ones() {
        let from = [some(200, 38, 1), some(200, 30, 2)];
        for (wide, high) in [(203, 700), (PIECE, PIECE), (31, 33), (5, 3)] {
            let all = quilt(&from, wide, high, 0);
            assert_eq!(all.rows.len(), wide * high);
            // every colour is one of theirs, and none is left out
            assert!(all.rows.iter().all(|c| from.iter().any(|f| f.rows.contains(c))), "{wide} x {high}");
        }
        // always the same
        assert!(quilt(&from, 120, 90, 0).rows == quilt(&from, 120, 90, 0).rows);
        // no row comes again where it would be seen: a strip of 28 did, again and again
        let all = quilt(&from, 203, 700, 0);
        let row = |y: usize| &all.rows[y * 203..(y + 1) * 203];
        assert!((1..300).all(|by| (0..400).filter(|y| row(*y) == row(y + by)).count() == 0));
        // too little to begin with
        assert!(quilt(&[some(10, 10, 3)], 20, 20, 0).rows.iter().all(|c| *c == [0; 3]));
    }
}
