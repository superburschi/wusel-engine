// SPDX-License-Identifier: GPL-3.0-or-later

//! All of it together: where everything comes from, a picture of a world, and a match of the second game.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Result;
use wusel_gpu::Camera;
use wusel_gpu::gpu::Gpu;
use wusel_gpu3d::crowd::Crowd;
use wusel_gpu3d::{Light, Renderer, Terrain, View, World};
use wusel_view_s2::scene::Scene;

use crate::air::Air;
use crate::cast::{Cast, everybody};
use crate::free::{Files, Free};
use crate::hand::{Hand, submit};
use crate::pick::Sight;
use crate::pose::Site;
use crate::second::{Choice, Second, homes, names};
use crate::set::{Set, Sets};
use crate::stage::Stage;
use crate::stock::{Shelf, Stock, Wanted};
use crate::{Ground, wild};

/// Where everything comes from.
pub struct Sources {
    /// The folder of the fourth game: the painted ground
    pub fourth: PathBuf,
    /// Our own pictures of the ground, seen from close by
    pub files: Files,
    pub sets: Arc<Sets>,
}

impl Sources {
    /// Models of people and houses, the best ones first, and the folder of the fourth game. What grows is
    /// in our own `files`.
    pub fn new(mut sets: Vec<Box<dyn Set>>, fourth: &Path, files: Files) -> Sources {
        sets.push(Box::new(Free::new(files.clone())));
        Sources { fourth: fourth.to_owned(), files, sets: Sets::new(sets).into() }
    }
}

/// A world as it is on the card.
pub struct Show {
    pub renderer: Renderer,
    pub terrain: Terrain,
    pub crowd: Crowd,
    /// Does the pass it is painted in count for the size of the next pictures? Then that one gets
    /// [`Renderer::last`], and [`Renderer::done`] has to follow.
    pub whole: bool,
    /// Tells how many milliseconds the processor has worked, for whoever wants to know
    pub watch: Option<fn() -> f64>,
    /// How many of them the last picture took: the land, what stands there and moves, handing it over, and until the card has it
    pub spent: [f32; 4],
    hand: Option<Hand>,
}

impl Show {
    pub fn new(renderer: Renderer, terrain: Terrain, crowd: Crowd) -> Show {
        Show { renderer, terrain, crowd, whole: false, watch: None, spent: [0.0; 4], hand: None }
    }

    /// What one walks on there.
    pub fn ground(&self) -> Ground<'_> {
        Ground(self.terrain.land())
    }

    /// Draws all of `size`. `time` in seconds moves water, grass and clouds; what the stage holds has been told before.
    pub fn draw(&mut self, gpu: &Gpu, target: &wgpu::TextureView, size: (u32, u32), view: &View, time: f32, stage: Option<&mut Stage>) {
        self.picture(gpu, Some(target), size, view, time, stage);
    }

    /// The same for whoever has a pass of their own, in which [`Show::paint`] follows. [`Show::handed`] before that
    /// goes to the card.
    pub fn prepare(&mut self, gpu: &Gpu, size: (u32, u32), view: &View, time: f32, stage: Option<&mut Stage>) {
        self.picture(gpu, None, size, view, time, stage);
    }

    /// Waits until the card has what was prepared: a thread hands it over meanwhile.
    pub fn handed(&mut self) {
        if let Some(hand) = &mut self.hand {
            hand.wait();
        }
    }

    /// Lays the picture over the pass's viewport.
    pub fn paint(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.renderer.paint(pass);
    }

    fn picture(&mut self, gpu: &Gpu, target: Option<&wgpu::TextureView>, size: (u32, u32), view: &View, time: f32, mut stage: Option<&mut Stage>) {
        self.handed();
        let watch = self.watch.unwrap_or(|| 0.0);
        let mut times = vec![watch()];
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        self.renderer.guest = target.is_none() && !self.whole;
        let part = self.renderer.begin(gpu, &mut encoder, size);
        // (both are asked)
        if self.crowd.renewed() | self.terrain.renewed() {
            self.renderer.changed();
        }
        let light = &Light { fades: wild::fades(view), ..wild::LIGHT };
        let (far, high) = (light.fades[1], part.1 as f32 / self.renderer.care.coarse);
        let suns = &self.renderer.suns(view, light);
        self.terrain.look(gpu, &self.renderer, &mut encoder, view, suns, (far, part));
        times.push(watch());
        self.crowd.look(&self.terrain.shape, view, suns, far, high);
        if let Some(stage) = &mut stage {
            stage.look(gpu, (&self.terrain.shape, view, suns), far, high);
        }
        times.push(watch());
        let (things, shading) = (self.crowd.seen(), self.crowd.shading());
        let world = World {
            light,
            time,
            land: Some(&self.terrain),
            places: self.crowd.places(),
            things: &things,
            stamps: Some(self.crowd.stamps()),
            moving: stage.as_deref().map(Stage::moving),
            smoke: stage.as_deref().and_then(Stage::smoke),
            suns,
            shading: shading.each_ref().map(|s| &s[..]),
        };
        self.renderer.prepare(gpu, &mut encoder, size, view, world);
        if let Some(target) = target {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("window"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Default::default(),
                })],
                timestamp_writes: self.renderer.last(),
                ..Default::default()
            });
            self.renderer.paint(&mut pass);
            drop(pass);
            self.renderer.done(&mut encoder);
        }
        times.push(watch());
        if target.is_none() {
            self.hand = self.hand.take().or_else(Hand::new);
        }
        let ticket = self.renderer.pace.ticket();
        match &mut self.hand {
            Some(hand) if target.is_none() => hand.give(&gpu.queue, encoder, ticket),
            _ => submit((gpu.queue.clone(), encoder, ticket)),
        }
        times.push(watch());
        self.spent = std::array::from_fn(|i| (times[i + 1] - times[i]) as f32);
    }

    /// Was everything there for the last picture, or will the next one from there be sharper?
    pub fn settled(&self) -> bool {
        self.terrain.settled()
    }

    /// Triangles of the last picture, for people who want to know.
    pub fn told(&self, stage: Option<&Stage>) -> String {
        let ([ground, water, grass], [many, triangles, stamps, shading]) = (self.terrain.triangles(), self.crowd.count());
        let [tiles, ..] = self.terrain.painted();
        let life = stage.map_or_else(String::new, |stage| {
            let [many, triangles, shading, own] = stage.moving().count();
            let clouds = stage.smoke().map_or(0, |s| s.count());
            format!("; {many} moving {triangles}, for the sun {shading}, {own} poses of their own, {clouds} clouds")
        });
        format!("triangles: ground {ground} in {tiles} tiles, water {water}, grass {grass}, {many} things {triangles}, {stamps} pictures of things, for the sun {shading}{life}")
    }
}

/// A match of the second game, or of the first one: it is told by the same scene as `wusel-view-s2` draws, but
/// with the whole map in it.
pub struct Played {
    pub show: Show,
    pub stage: Stage,
    pub second: Second,
}

impl Played {
    pub fn new(gpu: &Gpu, renderer: Renderer, Sources { fourth, files, sets, .. }: &Sources, scene: &Scene, choice: &Choice) -> Result<Played> {
        let cast = Second::cast(scene, &sets.folks().into_iter().collect::<Vec<_>>(), choice);
        let folks: std::collections::BTreeSet<_> = cast.iter().map(|(_, by)| *by).collect();
        let houses = homes(scene);
        let wanted = Wanted { houses: folks.iter().flat_map(|folk| houses.iter().map(|house| (*folk, *house))).collect(), folks, alive: true };
        let began = std::time::Instant::now();
        let after = |what: &str| log::info!("{what} after {:.1} s", began.elapsed().as_secs_f32());
        let things = || -> Result<_> {
            let mut shelf = Shelf::default();
            let mut stock = Stock::new(gpu, &renderer, sets, &wanted, &mut shelf)?;
            after("houses");
            stock.sow(gpu, &renderer, names(&scene.land), &mut shelf)?;
            after("plants");
            let air = Air::new(gpu, &renderer, sets)?;
            let company = Cast::new(gpu, &renderer, sets, &everybody(&wanted.folks), (&stock, &shelf, air.as_ref()))?;
            after("people");
            Ok((stock, air, company, Crowd::new(gpu, &renderer, shelf.models, shelf.kinds, Vec::new())))
        };
        // (one doesn't have to wait for the other)
        let (ground, things) = std::thread::scope(|scope| {
            let ground = scope.spawn(|| {
                let look = wild::ground(&renderer, Second::large(&scene.land), (fourth, files));
                after("ground");
                look
            });
            let things = things();
            (ground.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)), things)
        });
        let (ground, (stock, air, company, crowd)) = (ground?, things?);
        let (second, land) = Second::new(scene, &stock, cast, choice);
        let terrain = renderer.terrain(gpu, land, &ground);
        after("land");
        gpu.memory().inspect(|memory| log::info!("the card's memory: {memory}"));
        // (they are only read once, and are large)
        sets.rest();
        let mut played = Played { show: Show::new(renderer, terrain, crowd), stage: Stage::new(stock, company, air), second };
        played.tell(scene);
        // (paths and all that would otherwise come little by little while somebody looks)
        played.show.terrain.settle(gpu);
        after("changes");
        Ok(played)
    }

    /// What there is to be seen from now on.
    pub fn tell(&mut self, scene: &Scene) {
        self.tell_on(scene, 0..scene.land.height.into());
    }

    /// The same, but trees, stones and whatever else stands still may be missing in the scene outside of these rows:
    /// it stays as it was told the last time.
    pub fn tell_on(&mut self, scene: &Scene, rows: Range<usize>) {
        self.show.handed();
        self.second.show(scene, rows, &mut self.show.terrain, &mut self.show.crowd, &mut self.stage);
    }

    pub fn draw(&mut self, gpu: &Gpu, target: &wgpu::TextureView, size: (u32, u32), view: &View) {
        self.second.know(gpu, &mut self.show.renderer);
        let time = self.stage.time();
        self.show.draw(gpu, target, size, view, time, Some(&mut self.stage));
    }

    /// See [`Show::prepare`]; [`Show::paint`] and [`Show::handed`] follow.
    pub fn prepare(&mut self, gpu: &Gpu, size: (u32, u32), view: &View) {
        self.show.handed();
        self.second.know(gpu, &mut self.show.renderer);
        let time = self.stage.time();
        self.show.prepare(gpu, size, view, time, Some(&mut self.stage));
    }

    /// What is where on the picture, for whoever has a mouse or wants to draw something on it.
    pub fn sight(&self, view: &View, size: (u32, u32)) -> Sight<'_> {
        Sight::new(self, view, [size.0 as f32, size.1 as f32])
    }

    /// Where a node of the scene is.
    pub fn place(&self, x: u16, y: u16) -> [f32; 2] {
        self.show.terrain.shape.place(self.second.node(x, y))
    }

    pub fn pixels(&self) -> [f32; 2] {
        self.second.pixels()
    }

    /// For a [`crate::pose::Pose`]: what a flat picture with this camera shows.
    pub fn site<'a>(
        &'a self,
        camera: Camera,
        size: (u32, u32),
        keep: &'a dyn Fn([f32; 2]) -> [f32; 2],
        walls: &'a dyn Fn([f32; 3]) -> bool,
    ) -> Site<'a> {
        Site { ground: self.show.ground(), flat: self.second.scale().flat(), camera, size, keep, walls }
    }

    /// Is that in a house, or so close to its wall that one would see through it?
    pub fn walls(&self, [x, y, z]: [f32; 3]) -> bool {
        const CLOSE: f32 = 0.7;
        let shape = &self.second.shape;
        self.second.boxes(&self.stage.stock).any(|(_, place, [low, high])| {
            let [dx, dz] = shape.way([place.at[0], place.at[2]], [x, z]);
            let at = place.within([dx, y - place.at[1], dz]);
            let close = CLOSE / place.size;
            (0..3).all(|i| at[i] > low[i] - close && at[i] < high[i] + close)
        })
    }
}
