// SPDX-License-Identifier: GPL-3.0-or-later

//! The land of Settlers IV from far away: trees, stones, plants, waves and border stones as a
//! [`Crowd`] that stays on the card.
//!
//! Near, every picture puts together what stands in view. Of a large map that is half a million
//! trees when it is seen as a whole, and hardly any of them has changed since the picture before.
//! Here only the rows of the map are looked at in which something is other than it was; houses and
//! whoever moves are drawn between the rows as ever.

use crate::gpu::Gpu;
use crate::landscape::point_pos;
use crate::objects::{self, OBJECTS_SET, Sets, Shows, TreeFalls};
use crate::spots::Spots;
use crate::worn::Worn;
use std::ops::Range;
use wusel_formats::gfx::GfxFile;
use wusel_game::fog::Fog;
use wusel_game::game::Game;
use wusel_game::grid::Pos;
use wusel_game::world::World;
use wusel_gpu::crowd::{Crowd, One, Places, Series, Small};
use wusel_threads::pieces::Pieces;
use wusel_threads::pool;

/// Pixels of the screen for one of the land: only below this. The game's own steps end far above.
pub(crate) const BELOW: f32 = 0.2;
/// The rows of the map in as many pixels of the screen are drawn at once, before the houses and
/// people in them.
const AT_ONCE: f32 = 2.4;

/// The job of the border stones: a picture for each colour.
const BORDER_JOB: usize = 533;
/// Directions a job can have.
const DIRECTIONS: usize = 16;

/// What the card has of a job in one direction.
#[derive(Clone, Copy, Default)]
enum Job {
    #[default]
    Unknown,
    /// It has no pictures.
    Nothing,
    Has(Series),
}

/// What the rows were made from.
#[derive(Default)]
struct Seen {
    height: Pieces<u8>,
    ground: Pieces<u8>,
    shade: Pieces<u8>,
    deco: Pieces<u16>,
    deco_stage: Pieces<u8>,
    owner: Pieces<u8>,
    border: Pieces<bool>,
    fog: Vec<u8>,
    /// Whose, and which one.
    fog_version: Option<(u8, u64)>,
    /// The picture of everybody's border stones.
    stones: Vec<usize>,
}

pub(crate) struct Far {
    crowd: Crowd,
    places: Places,
    /// By job and direction.
    jobs: Vec<Job>,
    seen: Seen,
    /// The rows that are to be made anew.
    stale: Vec<bool>,
    /// There are more pictures than the card takes.
    full: bool,
    /// The rows in view, and how many of them are drawn at once.
    rows: Range<usize>,
    slice: usize,
}

/// One row: who stands there, trees that begin to fall, and jobs without pictures yet.
#[derive(Default)]
struct Row {
    all: Vec<(i32, One)>,
    falls: Vec<(usize, u8)>,
    missing: Vec<usize>,
}

/// What a row is made from.
struct Land<'a> {
    g: &'a Game,
    fog: Option<&'a Fog>,
    spots: &'a Spots,
    gfx: &'a GfxFile,
    falls: &'a TreeFalls,
    stones: &'a [usize],
    tint: fn(u8, bool) -> Option<[u8; 4]>,
}

impl Far {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        Self {
            crowd: Crowd::new(device, format),
            places: Places::default(),
            jobs: Vec::new(),
            seen: Seen::default(),
            stale: Vec::new(),
            full: false,
            rows: 0..0,
            slice: 1,
        }
    }

    /// Brings the rows in view up to date. `tint`: of a cell's fog, for objects (or else for border
    /// stones). Returns whether they can be drawn from here.
    #[allow(clippy::too_many_arguments)]
    pub fn follow(
        &mut self,
        gpu: &Gpu,
        g: &Game,
        fog: Option<&Fog>,
        spots: &Spots,
        worn: &Worn,
        sets: &mut Sets,
        falls: &mut TreeFalls,
        rows: (i32, i32),
        zoom: f32,
        tint: fn(u8, bool) -> Option<[u8; 4]>,
    ) -> bool {
        let Some(gfx) = sets.get(OBJECTS_SET).filter(|_| !self.full) else { return false };
        let w = &g.world;
        let row = |y: i32| y.clamp(0, w.h) as usize;
        self.rows = row(rows.0)..row(rows.1);
        self.slice = (AT_ONCE / (crate::landscape::TILE_H * zoom)).round().max(1.0) as usize;
        self.look(g, fog, gfx, worn);
        falls.tidy(w, g.tick);
        let mut todo: Vec<usize> = self.rows.clone().filter(|&y| self.stale[y]).collect();
        // (a second time for rows with something that nobody has seen before)
        while !todo.is_empty() {
            let land = Land { g, fog, spots, gfx, falls, stones: &self.seen.stones, tint };
            let jobs = &self.jobs;
            let made = pool::map(todo.len(), |n| land.row(todo[n] as i32, jobs));
            let mut again = Vec::new();
            let mut missing = Vec::new();
            for (y, mut row) in todo.into_iter().zip(made) {
                row.falls.iter().for_each(|(cell, stage)| falls.begins(*cell, *stage, g.tick));
                if row.missing.is_empty() {
                    row.all.sort_by_key(|one| one.0);
                    self.places.set(y, row.all.into_iter().map(|one| one.1).collect());
                    self.stale[y] = false;
                } else {
                    missing.append(&mut row.missing);
                    again.push(y);
                }
            }
            missing.sort_unstable();
            missing.dedup();
            if !self.load(gpu, gfx, &missing) {
                log::info!("far land: no room for more pictures");
                self.full = true;
                self.places = Places::default();
                return false;
            }
            todo = again;
        }
        self.places.send(&gpu.device, &gpu.queue);
        true
    }

    /// The match is at another time now.
    pub fn forget(&mut self) {
        self.stale.fill(true);
    }

    /// Finds the rows in which something has changed.
    fn look(&mut self, g: &Game, fog: Option<&Fog>, gfx: &GfxFile, worn: &Worn) {
        let w = &g.world;
        let (width, height) = (w.w.max(1) as usize, w.h.max(0) as usize);
        let stones: Vec<usize> = {
            let frames = gfx.frame_count(BORDER_JOB, 0).max(1);
            (0..=g.players.len()).map(|p| worn.drawn((p.max(1) - 1) as u8) % frames).collect()
        };
        let s = &mut self.seen;
        if self.stale.len() != height || s.deco.len() != w.deco.len() || s.stones != stones {
            self.places = Places::new(height);
            self.stale = vec![true; height];
            self.jobs.resize(gfx.job_count() * DIRECTIONS, Job::Unknown);
            s.stones = stones;
        } else {
            let stale = &mut self.stale;
            let mut row = |i: usize| stale[i / width] = true;
            s.height.differences(&w.height).for_each(|d| row(d.0));
            s.ground.differences(&w.ground).for_each(|d| row(d.0));
            s.shade.differences(&w.shade).for_each(|d| row(d.0));
            s.deco.differences(&w.deco).for_each(|d| row(d.0));
            s.deco_stage.differences(&w.deco_stage).filter(|d| w.deco[d.0] != 0).for_each(|d| row(d.0));
            s.border.differences(&g.mil.border).for_each(|d| row(d.0));
            s.owner.differences(&w.owner).filter(|d| g.mil.border[d.0]).for_each(|d| row(d.0));
        }
        s.height.clone_from(&w.height);
        s.ground.clone_from(&w.ground);
        s.shade.clone_from(&w.shade);
        s.deco.clone_from(&w.deco);
        s.deco_stage.clone_from(&w.deco_stage);
        s.border.clone_from(&g.mil.border);
        s.owner.clone_from(&w.owner);
        let version = fog.map(|f| (f.player, f.version));
        if s.fog_version == version && s.fog.len() == fog.map_or(0, |f| f.shown.len()) {
            return;
        }
        s.fog_version = version;
        let Some(fog) = fog.filter(|f| f.shown.len() == s.fog.len()) else {
            s.fog = fog.map(|f| f.shown.clone()).unwrap_or_default();
            self.stale.fill(true);
            return;
        };
        let mut both: Vec<(&mut [u8], &[u8], bool)> =
            s.fog.chunks_mut(width).zip(fog.shown.chunks(width)).map(|(was, is)| (was, is, false)).collect();
        // (some rows together: comparing one takes no time)
        let mut parts: Vec<_> = both.chunks_mut(256).collect();
        pool::each(&mut parts, |_, part| {
            for (was, is, other) in part.iter_mut().filter(|(was, is, _)| was != is) {
                was.copy_from_slice(is);
                *other = true;
            }
        });
        for (y, _) in both.iter().enumerate().filter(|(_, row)| row.2) {
            // (whether a wave is seen depends on the two rows below it)
            let reach = y.saturating_sub(2)..(y + 1).min(height);
            self.stale[reach].fill(true);
        }
    }

    /// Takes the pictures of these jobs in; `false`: there is no more room.
    fn load(&mut self, gpu: &Gpu, gfx: &GfxFile, missing: &[usize]) -> bool {
        // (as near: every direction has as many pictures as the first one)
        let images = |n: usize| {
            let (job, dir) = (n / DIRECTIONS, n % DIRECTIONS);
            (0..gfx.frame_count(job, 0).max(1)).map_while(move |frame| gfx.frame(job, dir, frame))
        };
        let all: Vec<usize> = missing.iter().flat_map(|n| images(*n)).collect();
        let mut small = pool::map(all.len(), |i| match objects::decoded(gfx, all[i], 0) {
            Some(img) => {
                let scale = if img.half_scale() { 0.5 } else { 1.0 };
                Small::of((img.width, img.height), &img.rgba, scale, [-img.left as f32 * scale, -img.top as f32 * scale])
            }
            None => Small::of((0, 0), &[], 1.0, [0.0; 2]),
        })
        .into_iter();
        for &n in missing {
            let series: Vec<Small> = small.by_ref().take(images(n).count()).collect();
            self.jobs[n] = if series.is_empty() {
                Job::Nothing
            } else {
                match self.crowd.add(&gpu.device, &gpu.queue, &series) {
                    Some(series) => Job::Has(series),
                    None => return false,
                }
            };
        }
        true
    }

    /// Before the pass.
    pub fn prepare(&self, gpu: &Gpu, view: [[f32; 4]; 4], zoom: f32, tick: u32) {
        self.crowd.look(&gpu.queue, view, zoom, tick);
    }

    /// Those behind the cells of row `after` and up to those of `upto`, with other things between
    /// them: `rows` are theirs in order, `u32::MAX` above everything; `others` draws some of them.
    pub fn draw(&self, pass: &mut wgpu::RenderPass, after: Option<i32>, upto: Option<i32>, rows: &[u32], mut others: impl FnMut(&mut wgpu::RenderPass, Range<usize>)) {
        let end = |row: i32| usize::try_from(row + 1).unwrap_or(0).clamp(self.rows.start, self.rows.end);
        let own = after.map_or(self.rows.start, end)..upto.map_or(self.rows.end, end);
        let place = |row: i32| rows.partition_point(|&r| r <= row.max(0) as u32);
        let which = after.map_or(0, place)..upto.map_or(rows.len(), place);
        for (own, which) in turns(own, which, rows, self.slice) {
            self.crowd.draw(pass, &self.places, own);
            others(pass, which);
        }
    }
}

/// In turns: so many rows of those that stay, then the others (`rows`: where they are) in them.
fn turns(own: Range<usize>, which: Range<usize>, rows: &[u32], slice: usize) -> Vec<(Range<usize>, Range<usize>)> {
    let (mut own, mut which) = (own, which);
    let mut all = Vec::new();
    while let Some(&row) = rows[which.clone()].first() {
        let next = (row as usize / slice + 1).saturating_mul(slice);
        let end = next.clamp(own.start, own.end);
        let last = if row == u32::MAX { which.end } else { which.start + rows[which.clone()].partition_point(|&r| (r as usize) < next) };
        all.push((own.start..end, which.start..last));
        (own.start, which.start) = (end, last);
    }
    all.push((own, which.end..which.end));
    all
}

impl Land<'_> {
    fn fog_at(&self, x: i32, y: i32) -> u8 {
        self.fog.map_or(0, |f| f.value(Pos::new(x, y)))
    }

    fn row(&self, y: i32, jobs: &[Job]) -> Row {
        let mut row = Row::default();
        let w: &World = &self.g.world;
        let mut add = |x: i32, job: usize, dir: usize, at: [f32; 2], one: &dyn Fn([f32; 2], Series) -> One| {
            let n = job * DIRECTIONS + dir;
            match jobs.get(n) {
                Some(Job::Has(series)) => row.all.push((x, one(at, *series))),
                Some(Job::Unknown) => row.missing.push(n),
                Some(Job::Nothing) | None => {}
            }
        };
        for &x in self.spots.waves.row(y, 0, w.w) {
            let i = (y * w.w + x) as usize;
            if w.shade[i] & 0x20 != 0 {
                continue;
            }
            let seen = objects::wave_seen(x, y, [w.w, w.h], w.ground[i], |x, y| self.fog_at(x, y) <= 3);
            let Some(((job, shift), tint)) = seen.zip((self.tint)(self.fog_at(x, y), true)) else { continue };
            let p = point_pos(x as u32, y as u32, 0);
            add(x, job, 0, [p[0] + shift[0], p[1] + shift[1]], &|at, series| One::moving(at, tint, series, y as u32));
        }
        for &x in self.spots.objects.row(y, 0, w.w) {
            let i = (y * w.w + x) as usize;
            let stage = w.deco_stage[i];
            let look = objects::object_look(self.gfx, w.deco[i], stage, x, y);
            let Some(((job, dir, shows), tint)) = look.zip((self.tint)(self.fog_at(x, y), true)) else { continue };
            let begun = if shows == Shows::Once { self.falls.begun(i, stage) } else { None };
            if shows == Shows::Once && begun.is_none() {
                row.falls.push((i, stage));
            }
            add(x, job, dir, point_pos(x as u32, y as u32, w.height[i]), &|at, series| match shows {
                Shows::All(ahead) => One::moving(at, tint, series, ahead),
                Shows::Once => One::once(at, tint, series, begun.unwrap_or(self.g.tick)),
                Shows::Last => One::still(at, tint, series, usize::MAX),
                Shows::This(n) => One::still(at, tint, series, n),
            });
        }
        for &x in self.spots.border_stones.row(y, 0, w.w) {
            let i = (y * w.w + x) as usize;
            let owner = w.owner[i];
            if self.g.is_guest(owner) {
                continue;
            }
            let Some(tint) = (self.tint)(self.fog_at(x, y), false) else { continue };
            let stone = self.stones.get(usize::from(owner)).copied().unwrap_or(0);
            add(x, BORDER_JOB, 0, point_pos(x as u32, y as u32, w.height[i]), &|at, series| One::still(at, tint, series, stone));
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_turns_with_houses() {
        let top = u32::MAX;
        // nobody else is there
        assert_eq!(turns(3..90, 0..0, &[], 1), [(3..90, 0..0)]);
        // row by row: those of a row stand before the trees in it
        let rows = [2, 5, 5, 9, 200, top, top];
        assert_eq!(turns(3..90, 0..7, &rows, 1), [(3..3, 0..1), (3..6, 1..3), (6..10, 3..4), (10..90, 4..5), (90..90, 5..7), (90..90, 7..7)]);
        // four rows at once
        assert_eq!(turns(3..90, 0..4, &rows, 4), [(3..4, 0..1), (4..8, 1..3), (8..12, 3..4), (12..90, 4..4)]);
        // only a part, for the things of another game between them
        assert_eq!(turns(6..8, 1..3, &rows, 4), [(6..8, 1..3), (8..8, 3..3)]);
    }
}
