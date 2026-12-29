//! New land: when the next tower is due, for the sake of what, and where.

use super::*;

impl EcoAi {
    /// Expansion manager: after every tower that got its first soldier it goes for the next one
    /// towards the same raw material, and for the next raw material if there was no place.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn expansion_manager(
        &mut self,
        g: &mut Desk,
        player: u8,
        pa: &mut PlayerAi,
        key: u32,
        act: &mut u32,
        cycle: &mut u8,
        outcome: &mut u8,
        again: &mut bool,
    ) {
        let own = self.own_squares(g, player);
        let p = player as usize;
        self.border = own
            .iter()
            .copied()
            .filter(|&(sx, sy)| {
                let full =
                    g.ai.res
                        .get(sx, sy)
                        .is_some_and(|s| s.owned_by(p) as i32 == SQ * SQ);
                !full
                    || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                        g.ai.res
                            .get(sx + dx, sy + dy)
                            .is_none_or(|s| (s.owned_by(p) as i32) < SQ * SQ)
                    })
            })
            .collect();
        while let Some(i) = self.exp_results.iter().position(|r| r.0 == key) {
            *outcome = if self.exp_results.remove(i).1 { 2 } else { 1 };
        }
        let wait = pa.dial(dial::EXPAND).map_or(EXPAND_WAIT, |p| (EXPAND_WAIT / 100 * p as u32).max(20));
        if *outcome != 0 {
            let sturdy = pa.sturdy(g);
            let aims = if sturdy { self.aims(g, player, pa) } else { EXPAND_CODES.to_vec() };
            if *outcome == 1 {
                // no tower: at once for the next one
                *again = true;
                *cycle += 1;
                if usize::from(*cycle) >= aims.len() {
                    *cycle = 0;
                }
            } else if sturdy {
                // (it lacks something else now)
                *cycle = 0;
            }
            if *again && *act > wait / 50 && !self.expansion_running() {
                self.start_expansion(aims[usize::from(*cycle) % aims.len()], key);
                *outcome = 0;
                *act = 0;
                *again = false;
            }
        } else if *act > wait - 10 {
            *outcome = 1;
            *act = 0;
            *cycle += 1;
        }
        *act = act.saturating_add(1);
    }

    /// Expansion event; returns (yielded, dead).
    pub(super) fn expand_event(
        &mut self,
        g: &mut Desk,
        player: u8,
        pa: &mut PlayerAi,
        x: &mut ExpEv,
    ) -> (bool, bool) {
        if let Some(id) = x.pending {
            let Some(ok) = self.take_result(id) else {
                return (true, false);
            };
            x.pending = None;
            if !ok {
                let target = x.aim;
                if x.next_best() {
                    return (false, false);
                }
                if let Some((sx, sy)) = target.filter(|_| pa.sturdy(g) && !x.anywhere) {
                    // nowhere towards these: then anywhere at the border
                    x.anywhere = true;
                    x.pending = Some(self.request(Goal::Tower { target: sq_center(sx, sy), squares: self.border.clone(), anywhere: true }));
                    return (false, false);
                }
            }
            if x.requester != 0 {
                self.exp_results.push((x.requester, ok));
            }
            return (false, true);
        }
        if !x.computed {
            x.computed = true;
            x.conc = self.concentrations(g, player, pa, x.code);
            if x.conc.is_empty() {
                // (the expansion manager isn't told: it waits and gives up)
                let manager = self.entries.iter().any(|(k, e)| *k == x.requester && matches!(e, Entry::Expansion { .. }));
                if x.requester != 0 && (!manager || pa.sturdy(g)) {
                    self.exp_results.push((x.requester, false));
                }
                return (false, true);
            }
            // (it asks for the tower at its next turn, after those who asked meanwhile)
            return (false, false);
        }
        if self.border.is_empty() {
            return (false, false);
        }
        if !pa.sturdy(g) {
            if self.tower_site() {
                return (true, false);
            }
            // The five richest places, a little less for every square in between; then a tower at
            // the border towards the one it is nearest to.
            let border = |s: (i32, i32)| self.border.iter().map(|&b| (hex_dist(b.0 - s.0, b.1 - s.1), b)).min_by_key(|x| x.0);
            let mut best: Vec<((i32, i32), u32, (i32, i32))> = match x.code {
                NEAR_BORDER => x.conc.iter().map(|&(s, amount)| (s, amount, s)).collect(),
                _ => x.conc.iter().filter_map(|&(s, amount)| border(s).filter(|b| b.0 <= 40).map(|(d, from)| (s, amount + 1000 - 3 * d as u32, from))).collect(),
            };
            best.sort_by_key(|&(s, value, _)| (std::cmp::Reverse(value), s));
            best.truncate(5);
            x.conc.retain(|c| best.iter().any(|b| b.0 == c.0));
            let Some(&(to, _, from)) = best.iter().min_by_key(|b| sq_center(b.2.0, b.2.1).dist(sq_center(b.0.0, b.0.1))) else {
                // (nothing within reach: it stays, and nobody else starts one before a tower gets
                // its first soldier)
                return (false, false);
            };
            x.aim = Some(to);
            x.pending = Some(self.request(Goal::Tower { target: sq_center(to.0, to.1), squares: vec![from], anywhere: false }));
            return (false, false);
        }
        // the 5 best by amount + 1000 − 3·d, d ≤ radius + 40
        let mut best: Vec<(i64, (i32, i32), (i32, i32))> = Vec::new();
        for &(s, amount) in &x.conc {
            let c = sq_center(s.0, s.1);
            let (d, bsq) = self
                .border
                .iter()
                .map(|&bs| (sq_center(bs.0, bs.1).dist(c), bs))
                .min()
                .unwrap();
            if d <= x.radius + 40 {
                best.push((amount as i64 + 1000 - 3 * d as i64, s, bsq));
            }
        }
        best.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        best.truncate(5);
        if best.is_empty() {
            x.radius += 50;
            if x.radius > g.world.w + g.world.h {
                if x.requester != 0 {
                    self.exp_results.push((x.requester, false));
                }
                return (false, true);
            }
            return (false, false);
        }
        if self.enough_begun(pa) || self.enough_towers(pa) {
            return (true, false);
        }
        // these five it tries, and no others
        x.conc.retain(|c| best.iter().any(|b| b.1 == c.0));
        let (_, s, _) = best[0];
        let target = sq_center(s.0, s.1);
        x.aim = Some(s);
        // border squares nearest to the target
        let mut bs: Vec<(i32, (i32, i32))> = self
            .border
            .iter()
            .map(|&q| (sq_center(q.0, q.1).dist(target), q))
            .collect();
        bs.sort();
        bs.truncate(3);
        let squares = bs.into_iter().map(|x| x.1).collect();
        x.pending = Some(self.request(Goal::Tower { target, squares, anywhere: false }));
        (false, false)
    }

    /// The squares next to the border with the most stones, coal, iron and gold around: what the
    /// original game takes for a tower that shall just bring more land. It adds up the squares
    /// around one of the border without starting again for the next of them, so that the last ones
    /// win.
    fn near_border(&self, g: &Game, player: u8) -> Vec<((i32, i32), u32)> {
        let mut v: Vec<((i32, i32), u32)> = Vec::new();
        for &(bx, by) in &self.border {
            let mut sum = 0;
            for x in bx - 2..bx + 2 {
                for y in by - 2..by + 2 {
                    let c = sq_center(x, y);
                    if !g.world.inside(c) || g.world.owner[g.world.idx(c)] == player && g.eco_of(c) == self.eco {
                        continue;
                    }
                    sum += [16, 48, 32, 96, 80].iter().map(|&code| sq_amount(g, x, y, code)).sum::<u32>();
                    sum += 20 * u32::from(g.ai.res.get(x, y).is_some_and(|q| q.ground[6] > 0));
                    match v.iter_mut().find(|e| e.0 == (x, y)) {
                        Some(e) => e.1 = e.1.max(sum),
                        None => v.push(((x, y), sum)),
                    }
                }
            }
        }
        v
    }

    /// Resource concentrations outside own territory.
    fn concentrations(&self, g: &Game, player: u8, pa: &PlayerAi, code: i32) -> Vec<((i32, i32), u32)> {
        let n = g.ai.res.w;
        let p = player as usize;
        let mut v = Vec::new();
        if code == NEAR_BORDER && !pa.sturdy(g) {
            return self.near_border(g, player);
        }
        for sy in 0..g.ai.res.h {
            for sx in 0..n {
                let s = &g.ai.res.sq[(sy * n + sx) as usize];
                if s.owned_by(p) > 0 || !pa.has_seen(g, (sx, sy)) {
                    continue;
                }
                // foreign land is not expansion space (the original aims at it, too)
                if pa.sturdy(g) && s.owners().any(|k| usize::from(k) != p) {
                    continue;
                }
                let a = if code == NEAR_BORDER {
                    4 * s.res[1] as u32
                        + 3 * s.res[2] as u32
                        + 2 * s.res[6] as u32
                        + 2 * s.res[7] as u32
                } else {
                    sq_amount(g, sx, sy, code)
                };
                if a > 0 {
                    v.push(((sx, sy), a));
                }
            }
        }
        if v.is_empty() && pa.blind() {
            // nothing known: into the unknown
            v.extend((0..g.ai.res.h).flat_map(|y| (0..n).map(move |x| (x, y))).filter(|&q| !pa.has_seen(g, q)).map(|q| (q, 1)));
        }
        v
    }
}
