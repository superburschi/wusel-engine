// SPDX-License-Identifier: GPL-3.0-or-later

//! What a fisher will bring from any place at any river, counted trip by trip as he looks for his places himself.
use wusel_game::{game::Game, grid::{Pos, Spiral}, ids::building as b};
/// The land around a site: who can stand where, and the fish.
pub struct Land { mid: Pos, walk: Vec<bool>, fish: Vec<u8>, block: Vec<(i32, i32)>, door: (i32, i32), pile: (i32, i32), radius: usize, pub stand: u32 }
const R: i32 = 52;
const N: i32 = 2 * R + 1;
impl Land {
    pub fn new(g: &Game, player: u8, mid: Pos) -> Land {
        let info = g.building_info(g.tribe_of(player), b::FISHERHUT).unwrap();
        let eco = g.eco_of(mid);
        let (mut walk, mut fish) = (vec![false; (N * N) as usize], vec![0; (N * N) as usize]);
        for y in -R..=R { for x in -R..=R {
            let p = mid.offset(x, y);
            if !g.world.inside(p) { continue; }
            let (i, k) = (g.world.idx(p), ((y + R) * N + x + R) as usize);
            walk[k] = g.eco_of(p) == eco && !g.world.blocked(p);
            let (fam, r) = (g.world.ground[i] >> 4, g.world.resource[i]);
            if (fam == 0 || fam == 6) && r >> 4 == 0 { fish[k] = r & 15; }
        } }
        let pile = info.piles.iter().find(|p| p.kind == 0).unwrap().offset;
        // work and rest of a trip without its ways, as the game counts them itself
        let stand = g.expected_at(player, b::FISHERHUT, mid, (0, 0)).map_or(230, |e| if e.work > 0 { e.work + e.rest } else { 230 });
        Land { mid, walk, fish, block: info.block.cells(info.hotspot).collect(), door: info.door, pile, radius: info.working_area_radius as usize, stand }
    }
    /// Fish after each of the given minutes.
    pub fn fish(&self, at: Pos, area: (i32, i32), minutes: &[u32]) -> Vec<f64> {
        let own = |p: Pos| self.block.contains(&(p.x - at.x, p.y - at.y));
        let k = |p: Pos| { let (x, y) = (p.x - self.mid.x + R, p.y - self.mid.y + R); (x >= 0 && y >= 0 && x < N && y < N).then_some((y * N + x) as usize) };
        let mut fish: Vec<f64> = self.fish.iter().map(|&f| f64::from(f)).collect();
        let s = Spiral::get();
        let near = s.up_to(2);
        let mid = at.offset(area.0, area.1);
        let last = s.last(self.radius) as u32;
        // each place he can stand on, with the river fields he would take from there, in his order
        let places: Vec<Option<(Pos, Vec<usize>)>> = s.entries[..last as usize].iter().map(|e| {
            let p = mid.offset(e.dx.into(), e.dy.into());
            let i = k(p)?;
            if !self.walk[i] || own(p) { return None; }
            let w: Vec<usize> = near.iter().filter_map(|e| k(p.offset(e.dx.into(), e.dy.into()))).filter(|&i| self.fish[i] > 0).collect();
            (!w.is_empty()).then_some((p, w))
        }).collect();
        let (door, pile) = (at.offset(self.door.0, self.door.1), at.offset(self.pile.0, self.pile.1));
        let (mut c0, mut c1, mut t, mut sum, mut out) = (0u32, 0u32, 0f64, 0f64, vec![]);
        const LUCK: f64 = 0.67;
        for &m in minutes {
            let end = f64::from(m * 840);
            let mut idle = 0;
            while t < end && idle < 40 {
                // (as `look_around` of the game; a point is empty when less than a third of a fish is left)
                c1 = c1.max(c0 + 75);
                let look = |from: u32, n: u32| (from..(from + n).min(last)).find_map(|i| places[i as usize].as_ref().and_then(|(p, w)| w.iter().find(|&&j| fish[j] > 0.33).map(|&j| (i, *p, j))));
                let mut found = look(c0, 75);
                if found.is_some() { c0 = 0; } else {
                    c0 += 75.min(last - c0.min(last));
                    found = look(c1, 50);
                    if let Some(f) = found { if f.0 <= 150 || c0 >= 150 { c0 = 0; } c1 = f.0; } else {
                        c1 += 50.min(last - c1.min(last));
                        if c0 >= last { (c0, c1) = (0, 0); } else if c1 >= last { c1 = 0; }
                    }
                }
                match found {
                    None => { t += 31.; idle += 1; }
                    Some((_, p, j)) => {
                        idle = 0;
                        let way = door.dist(p) as f64 + LUCK * f64::from(p.dist(pile) + pile.dist(door)) + (1. - LUCK) * f64::from(p.dist(door));
                        t += f64::from(self.stand) + 9. * way;
                        fish[j] -= LUCK; sum += LUCK;
                    }
                }
            }
            out.push(sum);
        }
        out
    }
}
