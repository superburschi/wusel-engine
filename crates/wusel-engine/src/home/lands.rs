// SPDX-License-Identifier: GPL-3.0-or-later

//! The pictures of the page "Which landscape?" of Settlers IV: the same piece of land, with a lake and
//! a mountain, on each of its grounds. The land is made up here; everything on it comes from the
//! player's own files, drawn as in a match, on a thread of its own.

use super::ground::S4;
use crate::gpu::Gpu;
use crate::landscape::{HEIGHT_PX, TILE_H, TILE_W};
use anyhow::Result;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};
use wusel_formats::landtex::{FIRST_SET, LandTextures, NEW_WORLD};
use wusel_input::draw::Image;
use wusel_map::doc::{Document, Game, Layer};
use wusel_map::edit::{Changed, Editor};
use wusel_map::grid::{Hex, hex};
use wusel_map::light;
use wusel_map_ui::eye::{Eye, Measure};
use wusel_map_ui::{Canvas, Moment};
use wusel_match::{GameId, files};
use wusel_ui::{draw::Pic, ui::Ui};

/// Pixels of a picture.
pub const SIZE: (u32, u32) = (720, 480);
/// Points of the made-up land on a side: more than is seen.
const SIDE: u16 = 96;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// So long somebody may wait for them before the page would be the first one...
pub const PATIENCE: Duration = Duration::from_secs(5);
/// ... and so long they may take at all. Later than that nobody is asked any more.
const AT_MOST: Duration = Duration::from_secs(15);

/// One for each value of the option `ground_set`; `None`: they cannot be made here.
type Made = Option<[Image; 4]>;

/// The pictures while they are being made, and what became of them.
#[derive(Default)]
pub struct Lands {
    coming: Option<(Receiver<Made>, Instant)>,
    made: Option<Made>,
}

impl Lands {
    /// All of them, if they do not come already.
    pub fn begin(&mut self, gpu: &Gpu) {
        if self.coming.is_some() || self.made.is_some() {
            return;
        }
        let Some(root) = files::folder(GameId::S4) else { return self.made = Some(None) };
        let gpu = gpu.clone();
        self.make(move || {
            let begun = Instant::now();
            let [old, new, snow] = pictures(&gpu, &root)?;
            let all = [both(&old, &new), old, new, snow];
            log::info!("the pictures of the grounds took {} ms", begun.elapsed().as_millis());
            Ok(all)
        });
    }

    fn make(&mut self, make: impl FnOnce() -> Result<[Image; 4]> + Send + 'static) {
        let (send, coming) = channel();
        let make = move || _ = send.send(make().inspect_err(|e| log::warn!("no pictures of the grounds: {e:#}")).ok());
        match std::thread::Builder::new().name("grounds".into()).spawn(make) {
            Ok(_) => self.coming = Some((coming, Instant::now())),
            Err(e) => {
                log::error!("no thread for the pictures of the grounds: {e}");
                self.made = Some(None);
            }
        }
    }

    /// Wait for them, but no longer than that.
    pub fn wait(&mut self, time: Duration) {
        let Some((coming, since)) = &self.coming else { return };
        self.made = match coming.recv_timeout(time) {
            Ok(made) => Some(made),
            // (the thread has failed, or it takes too long)
            Err(RecvTimeoutError::Disconnected) => Some(None),
            Err(RecvTimeoutError::Timeout) if since.elapsed() > AT_MOST => {
                log::warn!("the pictures of the grounds take too long");
                Some(None)
            }
            Err(RecvTimeoutError::Timeout) => return,
        };
        self.coming = None;
    }

    /// They are being made, or have been and nobody has taken them yet.
    pub fn is_coming(&self) -> bool {
        self.coming.is_some() || self.made.is_some()
    }

    /// What became of them; only once.
    pub fn take(&mut self) -> Option<Made> {
        self.wait(Duration::ZERO);
        self.made.take()
    }
}

/// They come long before their page is open, while others are seen that need a lot: so they are not lent,
/// for what is lent goes when nobody looks at it, and nobody makes these a second time.
pub fn hand_over(ui: &mut Ui, pic: Pic, i: &Image) {
    ui.picture(pic, i.w as f32, i.h as f32);
    ui.land(pic, i);
}

/// The land on each ground (snow, lava, snow in the new world) as it is seen in a match.
fn pictures(gpu: &Gpu, root: &Path) -> Result<[Image; 3]> {
    let gfx = root.join("Gfx");
    // (reading them takes most of the time)
    let (doc, old, new) = std::thread::scope(|s| {
        let doc = s.spawn(land);
        let new = s.spawn(|| LandTextures::open(&gfx, NEW_WORLD, true));
        let old = LandTextures::open(&gfx, FIRST_SET, true);
        (doc.join(), old, new.join())
    });
    let failed = |_| anyhow::anyhow!("a thread has failed");
    let (doc, old, mut new) = (doc.map_err(failed)??, old?, new.map_err(failed)??);
    let mut canvas = S4::plain(gpu, FORMAT, root, &old);
    canvas.show(&doc, &Changed { whole: true, ..Changed::default() });
    let measure = Measure { across: TILE_W, down: TILE_H, lift: HEIGHT_PX };
    let (x, y) = measure.flat(doc.grid().middle());
    // (the mountain stands higher than the land around it)
    let eye = Eye { middle: (x, y - 40.0), zoom: 1.0, size: SIZE };
    let mut draw = |ground: Option<&LandTextures>| -> Result<Image> {
        ground.into_iter().for_each(|g| canvas.lay(gpu, g));
        let rgba = crate::shot::pixels(gpu, FORMAT, SIZE, |view, _, _| canvas.draw(gpu, view, &Moment { doc: &doc, eye, time: 1.0 }))?;
        Ok(Image { w: SIZE.0, h: SIZE.1, rgba })
    };
    let first = draw(None)?;
    let lava = draw(Some(&new))?;
    new.take_snow(&old);
    Ok([first, lava, draw(Some(&new))?])
}

/// Each map as it is made: one ground up to a slanted line, the other one behind it.
fn both(left: &Image, right: &Image) -> Image {
    let (w, h) = (left.w as f32, left.h as f32);
    let mut out = left.clone();
    for (i, p) in out.rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i as u32 % left.w) as f32, (i as u32 / left.w) as f32);
        // how far to the right of the line
        let far = x - w / 2.0 - (h / 2.0 - y) * 0.35;
        if far > 0.0 {
            p.copy_from_slice(&right.rgba[i * 4..i * 4 + 4]);
        }
        if far.abs() < 1.5 {
            p[..3].fill(255);
        }
    }
    out
}

/// What grows on the meadows.
const WOODS: [&str; 6] = ["s4:tree01a", "s4:tree02a", "s4:tree03a", "s4:tree01b", "s4:tree04a", "s4:tree02b"];

/// A mountain with a cap, meadows with trees around it, and a lake before them.
fn land() -> Result<Document> {
    let mut e = Editor::new(Document::new(Game::S4, 0, SIDE, SIDE)?);
    let grid = *e.grid();
    let middle = grid.middle();
    // (places from the middle: down, and to the right as it is seen)
    let place = |right: f32, down: f32| middle + hex((right + down / 2.0).round() as i32, down.round() as i32);
    let steps = |from: &[(f32, f32, i32)], p: Hex| from.iter().map(|(x, y, r)| (p - place(*x, *y)).steps() - r).min().unwrap_or(0);
    let top = [(1.0, -9.0, 3), (-4.0, -7.0, 2), (5.0, -6.0, 2)];
    let lake = [(-5.0, 13.0, 2), (0.0, 14.0, 2), (-9.0, 12.0, 1)];
    // (always the same: no two pictures of it differ)
    let chance = |p: Hex, n: i32| (p.a.wrapping_mul(73_856_093) ^ p.b.wrapping_mul(19_349_663) ^ n.wrapping_mul(83_492_791)).unsigned_abs().wrapping_mul(2_654_435_761) >> 16;
    let woods = WOODS.map(|name| e.name(name)).into_iter().collect::<Result<Vec<u16>, _>>()?;
    e.begin("land");
    for i in 0..grid.len() {
        let p = grid.hex(i);
        let (up, wet) = (steps(&top, p), steps(&lake, p));
        // only some kinds of ground lie side by side, so they are rings
        let ground = match (up, wet) {
            (..=0, _) => 128,
            (1, _) => 129,
            (2, _) => 35,
            (3..=5, _) => 32,
            (6, _) => 33,
            (7, _) => 17,
            (_, ..=-1) => 1,
            (_, 0) => 0,
            (_, 1..=2) => 48,
            _ => 16,
        };
        let rough = (chance(p, 1) % 5) as i32;
        let high = match up {
            ..=2 => 70 - 3 * up + rough,
            3..=6 => 64 - 9 * (up - 2) + rough,
            7..=11 => 24 - 4 * (up - 6),
            _ => 2,
        };
        let high = high.min((wet.max(0) * 3).max(0));
        e.set(Layer::Ground, i, ground);
        e.set(Layer::Height, i, high.max(0) as u16);
        // (they are high: before the mountain nothing stands)
        let d = p - middle;
        let aside = (d.a as f32 - d.b as f32 / 2.0).abs() > 9.0 || d.b < -14;
        let tree = ground == 16 && wet > 4 && aside && chance(p, 2) % 100 < 5;
        e.set(Layer::Object, i, if tree { woods[chance(p, 3) as usize % woods.len()] } else { 0 });
    }
    for i in 0..grid.len() {
        if let Some(v) = light::value(e.doc(), &grid, i) {
            e.set(Layer::Light, i, v);
        }
    }
    e.commit();
    Ok(e.into_doc())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// There is a picture of every two kinds of ground that lie side by side.
    #[test]
    fn the_land_can_be_drawn() {
        let doc = land().unwrap();
        let grid = doc.grid();
        let ground = |i: usize| doc.get(Layer::Ground, i) as u8;
        for i in 0..grid.len() {
            for j in grid.neighbours(i).filter(|j| ground(*j) != ground(i)) {
                assert!(wusel_formats::landtex::transition(ground(i), ground(j)).is_some(), "{} beside {}", ground(i), ground(j));
            }
        }
        assert!([16, 32, 128, 0, 48].iter().all(|g| (0..grid.len()).any(|i| ground(i) == *g)));
        assert!((0..grid.len()).any(|i| doc.get(Layer::Object, i) != 0));
    }

    /// Whatever goes wrong with them is heard of, once: nobody waits for pictures that never come.
    #[test]
    fn what_became_of_them_is_known() {
        let long = Duration::from_secs(20);
        let picture = || Image { w: 1, h: 1, rgba: vec![0; 4] };
        let mut lands = Lands::default();
        assert!(!lands.is_coming() && lands.take().is_none());
        lands.make(move || Ok([picture(), picture(), picture(), picture()]));
        assert!(lands.is_coming());
        lands.wait(long);
        assert!(lands.take().is_some_and(|m| m.is_some()) && !lands.is_coming() && lands.take().is_none());
        // a file that cannot be read, and a thread that fails
        for make in [(|| anyhow::bail!("no such file")) as fn() -> Result<[Image; 4]>, || panic!("(meant to be)")] {
            let mut lands = Lands::default();
            lands.make(make);
            lands.wait(long);
            assert!(lands.take().is_some_and(|m| m.is_none()));
        }
        // one that takes far too long
        let (_open, never) = channel();
        let mut lands = Lands { coming: Some((never, Instant::now())), made: None };
        assert!(lands.take().is_none() && lands.is_coming());
        lands.coming.as_mut().unwrap().1 -= AT_MOST + Duration::from_secs(1);
        assert!(lands.take().is_some_and(|m| m.is_none()));
    }

    /// The page before may need so much that nothing else that is not seen stays; these do.
    #[test]
    fn they_stay_until_their_page_is_open() {
        use std::rc::Rc;
        use wusel_ui::{files::Change, node::id, node::picture, screen::Screen, skin::Plain, text::Fonts, ui::Source};
        let pic = id("ground");
        let screen = Screen::new(1920.0, 1080.0);
        let mut ui = Ui::new(Rc::new(Plain::read("", Vec::new()).unwrap()), Fonts::default(), screen);
        hand_over(&mut ui, pic, &Image { w: SIZE.0, h: SIZE.1, rgba: vec![0; (SIZE.0 * SIZE.1 * 4) as usize] });
        // (as much as may be kept, all of it later than these)
        let one = 2048.0 * 2048.0 * 4.0;
        for n in 0..=wusel_ui::files::kept(&screen) / one as usize {
            ui.paint(5.0 + n as f64);
            ui.lend(id("large").at(n), 2048.0, 2048.0);
        }
        ui.paint(100.0);
        assert!(ui.take_large().iter().any(|c| matches!(c, Change::Remove(_))), "something had to go");
        ui.open_as(id("page"), "landscape", Source::Made(Rc::new(move |_, _| picture(pic, 64.0, 48.0))));
        ui.paint(101.0);
        assert!(!ui.take_wanted().contains(&pic) && !ui.take_large().contains(&Change::Remove(pic)));
    }

    /// Each ground is another picture; that of the map shows two of them.
    #[test]
    fn four_pictures() {
        let Some(root) = files::folder(GameId::S4).filter(|r| r.join("Gfx/41.gh6").is_file()) else { return eprintln!("no Settlers IV with both grounds, not tested") };
        let gpu = Gpu::new(None, Gpu::instance(None)).unwrap();
        let begun = std::time::Instant::now();
        let [old, lava, snow] = pictures(&gpu, &root).unwrap();
        eprintln!("three pictures in {} ms", begun.elapsed().as_millis());
        let map = both(&old, &lava);
        if let Some(to) = std::env::var_os("WUSEL_LANDS").map(std::path::PathBuf::from) {
            for (name, i) in [("map", &map), ("first", &old), ("new-world", &lava), ("snow", &snow)] {
                crate::shot::save(&to.join(format!("{name}.png")), (i.w, i.h), &i.rgba).unwrap();
            }
        }
        // how many pixels of two pictures are not the same, of a hundred
        let differ = |a: &Image, b: &Image| a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)).filter(|(a, b)| a != b).count() * 100 / (SIZE.0 * SIZE.1) as usize;
        assert!(differ(&old, &lava) > 40 && differ(&old, &snow) > 40, "{} {}", differ(&old, &lava), differ(&old, &snow));
        // with snow only the mountain is another one
        let top = differ(&lava, &snow);
        assert!((2..40).contains(&top), "{top}");
        assert!(differ(&map, &old) > 10 && differ(&map, &lava) > 10);
        // the tops are bright with snow and dark with lava
        let bright = |i: &Image| i.rgba.chunks_exact(4).filter(|p| p[..3].iter().all(|c| *c > 190)).count();
        assert!(bright(&snow) > 4 * bright(&lava) + 500, "{} {}", bright(&snow), bright(&lava));
    }
}
