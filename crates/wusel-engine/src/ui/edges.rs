// SPDX-License-Identifier: GPL-3.0-or-later

//! On screens larger than the original knew: the side panel of Settlers IV goes on to the lower
//! edge, and with the option `to_the_edges` the messages take all of that edge beside it.

use super::glance::{CHOSEN, UNDER, outline};
use super::stone::{Stone, quilt};
use super::{Ui, tables};
use crate::objects::{Sets, SpriteCache};
use crate::sprite::{Batch, SpriteRef};
use wusel_formats::guidat::Container;

/// Surfaces of the side panel, from the small map down to the second view.
const PANEL: [u16; 5] = [0, 2, 4, 5, 6];
/// How wide it is below the small map.
pub const WIDTH: f32 = 210.0;
/// So much of the frame around a box of the panel is its upper and its lower edge.
const EDGE: f32 = 16.0;
/// In the picture of a box, what lies outside its thin golden line: left, above, right and below.
const OUTSIDE: [f32; 4] = [6.0, 3.0, 11.0, 6.0];
/// How thick that line is.
pub(super) const LINE: f32 = 3.0;
/// How thick the bar of brass at its side is.
const RIM: f32 = 5.0;
/// The one below the small map, in the picture of that page.
const BAR: [f32; 4] = [40.0, 168.0, 120.0, 4.0];
/// The brown stone below the small map in the picture of that page, as wide as the panel, with the bar at its side:
/// from which line to which.
const STONE: (f32, f32) = (180.0, 208.0);
/// Where in that page and in that of the tabs there is nothing but stone, down to the lower edge, and
/// where the bar at its side begins.
const PLAIN: [(usize, usize); 2] = [(0, 173), (3, 1)];
const AT_BAR: usize = 204;
/// In the picture of a box, its ground without the shadow of the frame: left, above, and how wide and high.
const GREEN: [usize; 4] = [16, 14, 172, 138];
/// Within that golden line, how far from it the green ground begins: left, above, right and below.
const WITHIN: [f32; 4] = [7.0, 7.0, 8.0, 3.0];
/// So wide is the ground of a box in the panel.
const GREEN_WIDE: usize = 178;
/// Over so many pixels a new piece of it goes over into what is there.
const SOFT: usize = 9;
/// So high a piece is put together of it ([`super::stone`]): the first that is as high as the window, so that
/// nothing of it is seen twice. (Windows higher than the last have it once more, mirrored.)
const PIECED: [usize; 4] = [720, 1080, 1440, 2160];
/// The window with the messages: its rows of text and the line for typing.
const ROWS: std::ops::RangeInclusive<u16> = 958..=961;
const TYPED: u16 = 969;

/// One side of a box, `long` pixels, made of the same side of a picture of `of` pixels: from
/// where to where in the picture, and where in the box. The middle is repeated, every other time
/// mirrored (it ends before it begins), so that no seam shows.
fn pieces(of: f32, long: f32) -> Vec<(f32, f32, f32)> {
    let edge = EDGE.min((long / 2.0).floor()).min(of / 2.0);
    let (first, last, end) = (edge, of - edge, long - edge);
    let mut all = vec![(0.0, first, 0.0)];
    let (mut at, mut mirrored) = (edge, false);
    while at < end && last > first {
        let part = (end - at).min(last - first);
        all.push(if mirrored { (last, last - part, at) } else { (first, first + part, at) });
        (at, mirrored) = (at + part, !mirrored);
    }
    all.push((last, of, end));
    all
}

/// The same without so much of the picture before the first and after the last piece.
fn without(of: f32, long: f32, before: f32, after: f32) -> Vec<(f32, f32, f32)> {
    let mut all: Vec<_> = pieces(of, before + long + after).into_iter().map(|(from, to, at)| (from, to, at - before)).collect();
    if let Some(first) = all.first_mut() {
        (first.0, first.2) = (before, 0.0);
    }
    if let Some(last) = all.last_mut() {
        last.1 -= after;
    }
    all
}

/// The same without the edges: nothing but the middle.
fn middle(of: f32, long: f32) -> Vec<(f32, f32, f32)> {
    let mut all = pieces(of, long + 2.0 * EDGE);
    all.pop();
    all.into_iter().skip(1).map(|(from, to, at)| (from, to, at - EDGE)).collect()
}

/// So much of a piece `of` pixels high, from `first` on, every other time mirrored, so that no seam shows.
/// It is laid from the lower end up: that one is the edge of the window, and what lies there stays where it is
/// when a box above is opened or folded.
fn stones(first: f32, of: f32, high: f32) -> Vec<(f32, f32, f32)> {
    let last = first + of;
    let mut all = Vec::new();
    let (mut left, mut mirrored) = (high, false);
    while left > 0.0 {
        let part = left.min(of);
        left -= part;
        all.push(if mirrored { (first + part, first, left) } else { (last - part, last, left) });
        mirrored = !mirrored;
    }
    all.reverse();
    all
}

/// See [`PIECED`].
fn pieced_high(screen: u32) -> usize {
    PIECED.into_iter().find(|h| *h >= screen as usize).unwrap_or(PIECED[PIECED.len() - 1])
}

/// Of these pieces what lies within `long` pixels from `start` on.
fn part_of(all: Vec<(f32, f32, f32)>, start: f32, long: f32) -> Vec<(f32, f32, f32)> {
    let cut = |(from, to, at): (f32, f32, f32)| {
        let (first, last, way) = (at.max(start), (at + (to - from).abs()).min(start + long), (to - from).signum());
        (last > first).then_some((from + way * (first - at), from + way * (last - at), first - start))
    };
    all.into_iter().filter_map(cut).collect()
}

/// So `high` a part of the stones that begins so far above the lower edge (`up`).
fn stones_from(first: f32, of: f32, up: f32, high: f32) -> Vec<(f32, f32, f32)> {
    part_of(stones(first, of, up.max(high)), 0.0, high)
}

/// Pieces of a picture beside and below each other, from a corner on.
fn lay(batch: &mut Batch, s: &SpriteRef, [x, y]: [f32; 2], across: &[(f32, f32, f32)], down: &[(f32, f32, f32)]) {
    for &(y0, y1, below) in down {
        for &(x0, x1, right) in across {
            let (w, h) = (x1 - x0, y1 - y0);
            batch.push_part(s, [x0, y0, w, h], [x + right, y + below, w.abs(), h.abs()], [255; 4]);
        }
    }
}

/// The window with the messages, `more` pixels wider: the rows grow, what stands at their end
/// moves along.
fn widened(window: &Container, more: u16) -> Container {
    let mut wide = window.clone();
    wide.width += more;
    let end = window.controls.iter().filter(|k| ROWS.contains(&k.id)).map(|k| k.x + k.width).max();
    for k in &mut wide.controls {
        if ROWS.contains(&k.id) || k.id == TYPED {
            k.width += more;
        } else if end.is_some_and(|end| k.x >= end) {
            k.x += more;
        }
    }
    wide
}

impl Ui {
    /// What is left below the side panel: x, y, width and height.
    pub(super) fn rest(&self) -> Option<[f32; 4]> {
        if crate::options::on("to_the_edges") || self.glance.takes_window() { self.left_below() } else { None }
    }

    fn left_below(&self) -> Option<[f32; 4]> {
        let panel = self.open.iter().filter_map(|d| self.page(d.container)).filter(|c| PANEL.contains(&c.slot));
        let end = if self.has_boxes() { self.below_end() as f32 } else { f32::from(panel.map(|c| c.y + c.height).max()?).max(self.army.end() as f32) };
        let left = self.screen.1 as f32 - end;
        (left > 0.0).then_some([0.0, end, WIDTH, left])
    }

    /// All of it if the panel goes on there, whatever stands on it. (The block of numbers has a box
    /// of its own else, as high as it is: `glance`.)
    pub(super) fn ground(&self) -> Option<[f32; 4]> {
        self.left_below().filter(|_| crate::options::on("to_the_edges") || !self.glance.in_block())
    }

    /// Between the pages of the panel and the boxes below them, if the page that belongs there is closed: the
    /// panel goes on there, too. (In the original one sees the land.)
    pub(super) fn gap(&self) -> Option<[f32; 4]> {
        if !super::army::is_modern() || self.has_boxes() || self.script.tutorial_game {
            return None;
        }
        let top = f32::from(self.container(tables::OVERVIEW)?.y);
        let above = self.open.iter().filter(|d| ![tables::OVERVIEW, tables::WINDOW].contains(&d.container)).filter_map(|d| self.page(d.container));
        let end = f32::from(above.filter(|c| PANEL.contains(&c.slot)).map(|c| c.y + c.height).max()?);
        let below = self.left_below().map_or(top, |r| r[1].min(top));
        (end < below).then_some([0.0, end, WIDTH, below - end])
    }

    /// The panel goes on there: nothing but its brown stone, or a box for the numbers that stand in it.
    pub(super) fn draw_rest(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch) {
        if let Some(gap) = self.gap() {
            self.draw_stone(gpu, cache, sets, batch, gap);
        }
        match self.ground() {
            Some(rest) if self.glance.in_block() && !self.has_boxes() => self.draw_panel_box(gpu, cache, sets, batch, rest),
            Some(rest) => self.draw_stone(gpu, cache, sets, batch, rest),
            None => {}
        }
    }

    /// A part of the panel's stone. There is one pattern for all of the panel, which never moves: whatever
    /// is opened or folded only covers more or less of it.
    fn draw_stone(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, [x, y, w, h]: [f32; 4]) {
        let key = (self.set, pieced_high(self.screen.1));
        if self.stone.is_none_or(|s| s.0 != key) {
            let pieced = sets.get(self.set).and_then(|gfx| self.pieced(gfx, key.1));
            self.stone = pieced.map(|rgba| (key, cache.atlas.add(device, queue, WIDTH as u32, key.1 as u32, &rgba, [0.0; 2])));
        }
        let up = self.screen.1 as f32 - y;
        if let Some((_, stone)) = &self.stone {
            return lay(batch, stone, [x, y], &[(0.0, w, 0.0)], &stones_from(0.0, key.1 as f32, up, h));
        }
        let Some(page) = self.container(0) else { return };
        let page = sets.get(self.set).and_then(|gfx| cache.get(device, queue, gfx, page.background.into(), 0));
        if let Some(page) = page {
            lay(batch, &page, [x, y], &[(0.0, w, 0.0)], &stones_from(STONE.0, STONE.1 - STONE.0, up, h));
        }
    }

    /// A box that is part of the panel, as wide as it: the golden line on the panel's stone, and within it green
    /// ground that does not move either.
    pub(super) fn draw_panel_box(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, all: [f32; 4]) {
        let [x, y, w, h] = all;
        self.draw_stone(gpu, cache, sets, batch, all);
        let [left, above, right, below] = OUTSIDE;
        self.draw_green_box(gpu, cache, sets, batch, [x + left, y + above, w - left - right, h - above - below]);
    }

    /// Green ground: there is one pattern for all boxes, too, which stays where it is. Its edges are soft: line by
    /// line from the outside, each less transparent.
    fn draw_green(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, [x, y, w, h]: [f32; 4]) {
        let key = (self.set, pieced_high(self.screen.1));
        if self.green.is_none_or(|s| s.0 != key) {
            let made = sets.get(self.set).and_then(|gfx| self.green_ground(gfx, key.1));
            self.green = made.map(|rgba| (key, cache.atlas.add(gpu.0, gpu.1, GREEN_WIDE as u32, key.1 as u32, &rgba, [0.0; 2])));
        }
        let Some((_, green)) = &self.green else { return };
        let up = self.screen.1 as f32 - y;
        let mut part = |[left, above, wide, high]: [f32; 4], alpha: u8| {
            let across = part_of(stones(0.0, GREEN_WIDE as f32, w), left, wide);
            for (y0, y1, down) in stones_from(0.0, key.1 as f32, up - above, high) {
                for &(x0, x1, right) in &across {
                    let r = [x + left + right, y + above + down, (x1 - x0).abs(), (y1 - y0).abs()];
                    batch.push_part(green, [x0, y0, x1 - x0, y1 - y0], r, [255, 255, 255, alpha]);
                }
            }
        };
        let rings = SOFT.min((w.min(h) / 2.0).max(0.0) as usize);
        for n in 0..rings {
            let (by, alpha) = (n as f32, ((n + 1) * 255 / (SOFT + 1)) as u8);
            let (wide, high) = (w - 2.0 * by, h - 2.0 * by);
            part([by, by, wide, 1.0], alpha);
            part([by, h - by - 1.0, wide, 1.0], alpha);
            part([by, by + 1.0, 1.0, high - 2.0], alpha);
            part([w - by - 1.0, by + 1.0, 1.0, high - 2.0], alpha);
        }
        let by = rings as f32;
        part([by, by, w - 2.0 * by, h - 2.0 * by], 255);
    }

    /// A high piece of green ground, put together like the stone: a box higher than the original's would have the
    /// same again, mirrored, and a line between the two.
    fn green_ground(&self, gfx: &wusel_formats::gfx::GfxFile, pieced: usize) -> Option<Vec<u8>> {
        let image = gfx.image(self.container(tables::OVERVIEW)?.background.into()).ok()?;
        let ([left, top, wide, high], across) = (GREEN, image.width as usize);
        if across < left + wide || (image.height as usize) < top + high {
            return None;
        }
        let at = |x: usize, y: usize| ((top + y) * across + left + x) * 4;
        let rows = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))).map(|(x, y)| at(x, y)).map(|i| [image.rgba[i], image.rgba[i + 1], image.rgba[i + 2]]).collect();
        Some(quilt(&[Stone { wide, rows }], GREEN_WIDE, pieced, 0).rows.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect())
    }

    /// A high piece of the panel's stone, as wide as it, with the bar at its side.
    fn pieced(&self, gfx: &wusel_formats::gfx::GfxFile, pieced: usize) -> Option<Vec<u8>> {
        let picture = |c: usize| gfx.image(self.container(c)?.background.into()).ok();
        let pictures = PLAIN.map(|(c, from)| (picture(c), from));
        let of = |(image, from): &(Option<wusel_formats::gfx::Image>, usize)| {
            let image = image.as_ref()?;
            let (wide, high) = (image.width as usize, image.height as usize);
            // (its last rows are the shadow of what is below)
            let rows = (*from..high.checked_sub(2)?).flat_map(|y| (0..AT_BAR).map(move |x| (y * wide + x) * 4));
            (wide >= WIDTH as usize).then(|| Stone { wide: AT_BAR, rows: rows.map(|i| [image.rgba[i], image.rgba[i + 1], image.rgba[i + 2]]).collect() })
        };
        let plain: Vec<Stone> = pictures.iter().filter_map(of).collect();
        let page = pictures[0].0.as_ref().filter(|p| !plain.is_empty() && p.height as f32 >= STONE.1)?;
        let stone = quilt(&plain, AT_BAR, pieced, 0);
        let (first, last) = (STONE.0 as usize, STONE.1 as usize);
        let mut rgba = Vec::with_capacity(WIDTH as usize * pieced * 4);
        for y in 0..pieced {
            stone.rows[y * AT_BAR..(y + 1) * AT_BAR].iter().for_each(|c| rgba.extend([c[0], c[1], c[2], 255]));
            // (the bar is the same all the way, but for its grain)
            let round = y % (2 * (last - first));
            let row = if round < last - first { first + round } else { last - 1 - (round - (last - first)) };
            let from = (row * page.width as usize + AT_BAR) * 4;
            rgba.extend_from_slice(&page.rgba[from..from + (WIDTH as usize - AT_BAR) * 4]);
        }
        Some(rgba)
    }

    /// A box with the frame and the ground of those in the side panel, of any size.
    pub(super) fn draw_box(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, [x, y, w, h]: [f32; 4]) {
        let Some(of) = self.container(tables::OVERVIEW) else { return };
        let ground = sets.get(self.set).and_then(|gfx| cache.get(device, queue, gfx, of.background.into(), 0));
        let Some(ground) = ground else { return };
        lay(batch, &ground, [x, y], &pieces(of.width.into(), w), &pieces(of.height.into(), h));
    }

    /// The same without the brown edge: the thin golden line, and the ground within it.
    pub(super) fn draw_golden(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, [x, y, w, h]: [f32; 4]) {
        let Some(of) = self.container(tables::OVERVIEW) else { return };
        let ground = sets.get(self.set).and_then(|gfx| cache.get(device, queue, gfx, of.background.into(), 0));
        let Some(ground) = ground else { return };
        let [left, above, right, below] = OUTSIDE;
        lay(batch, &ground, [x, y], &without(of.width.into(), w, left, right), &without(of.height.into(), h, above, below));
    }

    /// A window over the land: that line without the brown edge, and green ground.
    pub(super) fn draw_green_box(&mut self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, all: [f32; 4]) {
        let ([x, y, w, h], [left, above, right, below]) = (all, WITHIN);
        self.draw_golden(gpu, cache, sets, batch, all);
        self.draw_green(gpu, cache, sets, batch, [x + left, y + above, w - left - right, h - above - below]);
    }

    /// The lower edge of the frame around a larger small map, where the rest of the panel is not as
    /// wide as it: the bar of brass that is below the map, once more.
    pub(super) fn draw_map_foot(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch) {
        let Some(page) = self.container(0) else { return };
        let page = sets.get(self.set).and_then(|gfx| cache.get(device, queue, gfx, page.background.into(), 0));
        let Some(page) = page else { return };
        let (times, [x, y, _, thick]) = (self.map_times(), BAR);
        // (from the bar at the panel's side to that of the larger page)
        let (from, to) = (WIDTH - RIM, (WIDTH - RIM) * times);
        let bottom = self.map_shape().h as f32;
        batch.push_part(&page, [x, y, (to - from) / times, thick], [from, bottom - thick * times, to - from, thick * times], [255; 4]);
    }

    /// The ground of the side panel without its frame.
    pub(super) fn draw_ground(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, [x, y, w, h]: [f32; 4]) {
        let Some(of) = self.container(tables::OVERVIEW) else { return };
        let ground = sets.get(self.set).and_then(|gfx| cache.get(device, queue, gfx, of.background.into(), 0));
        let Some(ground) = ground else { return };
        lay(batch, &ground, [x, y], &middle(of.width.into(), w), &middle(of.height.into(), h));
    }

    /// A button with words: the panel's ground in a thin frame.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_button(&self, gpu: (&wgpu::Device, &wgpu::Queue), cache: &mut SpriteCache, sets: &mut Sets, batch: &mut Batch, white: &SpriteRef, r: [f32; 4], on: bool, hover: bool) {
        self.draw_ground(gpu, cache, sets, batch, r);
        let light = if on { 70 } else if hover { 40 } else { 0 };
        batch.push_rect(white, r, [255, 230, 160, light]);
        outline(batch, white, r, if on { CHOSEN } else { UNDER });
    }

    /// Once per frame: the open window with the messages is as wide as it should be, and at the
    /// lower edge.
    pub(super) fn fit_messages(&mut self) {
        let Some(c) = self.message_window() else { return };
        let Some(now) = self.container(c).cloned() else { return };
        let original = self.script.windows.entry(c).or_insert(now).clone();
        let room = (self.screen.0.min(u16::MAX.into()) as u16).saturating_sub(original.x);
        let more = if crate::options::on("to_the_edges") { room.saturating_sub(original.width) } else { 0 };
        let mut window = widened(&original, more);
        window.y = (self.screen.1.min(u16::MAX.into()) as u16).saturating_sub(window.height);
        self.dat.containers[c] = Some(window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without its brown edge a box is as large as it should be, and nothing of that edge is left.
    #[test]
    fn a_box_without_its_edge() {
        let [left, above, right, below] = OUTSIDE;
        for (of, long, before, after) in [(210.0, 46.0, left, right), (210.0, 300.0, left, right), (168.0, 38.0, above, below), (168.0, 32.0, above, below)] {
            let all = without(of, long, before, after);
            let mut at = 0.0;
            for (from, to, place) in &all {
                assert_eq!(*place, at, "{all:?}");
                assert!(from.min(*to) >= before && from.max(*to) <= of - after, "{all:?}");
                at += (to - from).abs();
            }
            assert_eq!((at, all[0].0, all[all.len() - 1].1), (long, before, of - after));
        }
    }

    /// As high as what is left, without a gap, and where two pieces touch they show the same line.
    #[test]
    fn stone_of_any_height() {
        for high in [1.0, 28.0, 57.0, 400.0] {
            let all = stones(STONE.0, STONE.1 - STONE.0, high);
            let mut at = 0.0;
            for (from, to, place) in &all {
                assert_eq!(*place, at);
                assert!(from.min(*to) >= STONE.0 && from.max(*to) <= STONE.1);
                at += (to - from).abs();
            }
            assert_eq!(at, high);
            assert!(all.windows(2).all(|two| two[0].1 == two[1].0));
        }
    }

    /// With more or less room above, every line stays where it was, counted from the lower edge.
    #[test]
    fn stone_that_stays() {
        let line = |high: f32, up: f32| {
            let y = high - up;
            let all = stones(0.0, 720.0, high);
            let (from, to, at) = all.into_iter().rfind(|p| p.2 <= y).unwrap();
            if to > from { from + (y - at) } else { from - (y - at) - 1.0 }
        };
        for up in [1.0, 30.0, 719.0, 720.0, 721.0, 900.0] {
            assert_eq!(line(901.0, up), line(1390.0, up), "{up}");
            assert_eq!(line(up, up), line(1600.0, up), "{up}");
        }
    }

    /// Without a gap, nothing stretched, both edges whole where there is room for them.
    #[test]
    fn a_box_of_any_size() {
        for (of, long) in [168.0_f32, 210.0].into_iter().flat_map(|of| [2.0, 8.0, 31.0, 32.0, 33.0, 56.0, 132.0, 168.0, 169.0, 416.0, 1392.0].map(|l| (of, l))) {
            let all = pieces(of, long);
            let edge = EDGE.min((long / 2.0).floor());
            let mut at = 0.0;
            for &(from, to, place) in &all {
                assert!((0.0..=of).contains(&from) && (0.0..=of).contains(&to), "{long}: {all:?}");
                assert!(place == at || place == long - edge, "{long}: {all:?}");
                at = place + (to - from).abs();
            }
            assert_eq!(at, long, "{all:?}");
            assert_eq!((all[0].1, all[all.len() - 1].0), (edge, of - edge));
            // (two pieces that touch show the same there)
            for two in all[1..all.len() - 1].windows(2) {
                assert_eq!(two[0].1, two[1].0, "{long}: {all:?}");
            }
        }
    }

    #[test]
    fn the_bar_below_the_map_is_long_enough() {
        for times in [1.5, 2.0] {
            assert!((WIDTH - RIM) * (times - 1.0) / times <= BAR[2], "{times}");
        }
    }

    #[test]
    fn ground_without_edges() {
        for long in [1.0, 20.0, 136.0, 137.0, 900.0] {
            let all = middle(168.0, long);
            assert!(all.iter().all(|p| p.0.min(p.1) >= EDGE && p.0.max(p.1) <= 168.0 - EDGE), "{all:?}");
            assert_eq!((all[0].2, all.iter().map(|p| (p.1 - p.0).abs()).sum::<f32>()), (0.0, long));
        }
    }

    #[test]
    fn rows_grow_and_what_ends_them_moves() {
        let control = |id, x, width| wusel_formats::guidat::Control {
            id,
            x,
            width,
            y: 0,
            height: 20,
            image: 0,
            edit_max: 0,
            edit_flags: 0,
            pressed_image: 0,
            tooltip: 0xFFFF,
            tooltip_extra: 0xFFFF,
            kind: 19,
            font: 9,
            state: 0,
            group: 0,
            param2: 0,
            text_format: 0,
        };
        let window = Container { index: 64, slot: 1, x: 206, y: 0, width: 775, height: 98, background: 0, flags: 0, controls: vec![control(958, 24, 720), control(962, 4, 20), control(966, 750, 25), control(968, 765, 10), control(969, 24, 720)] };
        let wide = widened(&window, 939);
        assert_eq!(wide.width, 1714);
        let now: Vec<(u16, u16)> = wide.controls.iter().map(|k| (k.x, k.width)).collect();
        assert_eq!(now, [(24, 1659), (4, 20), (1689, 25), (1704, 10), (24, 1659)]);
    }
}
