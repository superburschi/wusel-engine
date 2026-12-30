// SPDX-License-Identifier: GPL-3.0-or-later

//! The choice of graphics over a match, and that of the size of the interface, in all games: a key opens and closes
//! it, and a click takes one of them. The match goes on below it, and it stays open, so that somebody can compare. Only
//! what is possible here stands in it ([`crate::pictures`], [`crate::panel_size`]). Two more keys go on to the next one
//! and to the one before without it.

use crate::camera::Camera;
use crate::fade::{Asked, What, Who};
use crate::gpu::Gpu;
use crate::pictures::{self, Look};
use crate::sprite::{Atlas, Batch, SpritePipeline, SpriteRef};
use crate::text::{Align, CHOSEN, ROW, TextRenderer};
use crate::{Running, home, options, panel_size, signals};
use wusel_input::action::Action;
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

type Rect = [f32; 4];

/// The ground and its edge, what lies below a name, and that under the pointer.
const GROUND: [u8; 4] = [0, 0, 0, 184];
const EDGE: [u8; 4] = [255, 255, 255, 71];
const NAME: [u8; 4] = [255, 255, 255, 31];
const POINTED: [u8; 4] = [255, 255, 255, 77];
/// The corners of the chosen one, as Settlers IV has them.
const GOLD: [u8; 4] = [240, 192, 64, 255];
const CORNER: f32 = 9.0;
const THICK: f32 = 3.0;
/// Around everything, between two names, and around the letters of one.
const PAD: f32 = 12.0;
const GAP: f32 = 10.0;
const INNER: [f32; 2] = [14.0, 7.0];
/// A line of letters, and the title with what is free below it.
const LINE: f32 = 18.0;
const TITLE: f32 = 25.0;
/// So far from the upper edge it begins at least: the peace and up to two lines for the people there stand above it.
const TOP: f32 = 66.0;
/// In Widelands there is nothing above, and its messages begin a little below.
const TOP_OF_WL: f32 = 4.0;

/// What is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Looks,
    Sizes,
}

/// One of the names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Look(Look),
    /// In percent.
    Size(u32),
}

/// What stands in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct List {
    title: String,
    all: Vec<(Pick, String)>,
    now: usize,
    /// If there is only one: what is said instead.
    alone: Option<String>,
}

impl List {
    pub fn of_looks(looks: pictures::Looks) -> List {
        List { title: tr!("look-choice"), all: looks.all.into_iter().map(|(l, name)| (Pick::Look(l), name)).collect(), now: looks.now, alone: looks.alone }
    }

    /// `at`: see [`panel_size::sizes`].
    pub fn of_sizes(at: impl Fn(u32) -> u32) -> List {
        let (all, now) = panel_size::sizes(at);
        let alone = (all.len() < 2).then(|| tr!("size-alone"));
        List { title: tr!("size-choice"), all: all.into_iter().map(|p| (Pick::Size(p), format!("{p} %"))).collect(), now, alone }
    }
}

/// What there is to choose among for them; `None`: nothing at all.
fn list(r: &Running, who: Who, kind: Kind) -> Option<List> {
    if kind == Kind::Looks {
        return pictures::of(r, who).map(List::of_looks);
    }
    let view = (r.config.width, r.config.height);
    match who {
        Who::Table => r.table.as_ref().map(|t| List::of_sizes(|p| t.size_at(p))),
        // (one size for everybody who shares the window)
        Who::Beside | Who::Scene => r.scene.as_ref().map(|_| List::of_sizes(|p| panel_size::of_four(view, p))),
    }
}

#[derive(Default)]
pub(crate) struct Choice {
    /// Whose, and of what; closed: nobody's.
    open: Option<(Who, Kind)>,
    list: List,
    /// How large the window was.
    size: (u32, u32),
    /// The options when that was asked ([`options::version`]).
    of: u32,
    laid: Laid,
    pointer: (f32, f32),
    /// The button or finger that is still down began on it.
    pressed: bool,
    finger: Option<u64>,
    pane: Option<Pane>,
}

/// Where everything is, in pixels of the window.
#[derive(Clone, Debug, Default, PartialEq)]
struct Laid {
    all: Rect,
    names: Vec<Rect>,
}

/// Names that are so wide, in as many rows as they need, below a title: in the middle of a window that is so wide, from
/// `top` on. `k`: how large everything is.
fn laid(wide: &[f32], title: f32, window: f32, top: f32, k: f32) -> Laid {
    let room = (window / k - 2.0 * PAD - 8.0).max(1.0);
    let high = LINE + 2.0 * INNER[1];
    let mut rows: Vec<Vec<f32>> = vec![Vec::new()];
    let width = |row: &[f32]| row.iter().sum::<f32>() + GAP * row.len().saturating_sub(1) as f32;
    for w in wide.iter().map(|w| (w + 2.0 * INNER[0]).min(room)) {
        if rows.last().is_some_and(|r| !r.is_empty() && width(r) + GAP + w > room) {
            rows.push(Vec::new());
        }
        rows.last_mut().unwrap().push(w);
    }
    let inner = rows.iter().map(|r| width(r)).fold(title.min(room), f32::max);
    let all = [((window - (inner + 2.0 * PAD) * k) / 2.0).round(), top, (inner + 2.0 * PAD) * k, (2.0 * PAD + TITLE + rows.len() as f32 * (high + GAP) - GAP) * k];
    let mut names = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        let mut x = PAD + (inner - width(row)) / 2.0;
        for w in row {
            names.push([all[0] + x * k, top + (PAD + TITLE + n as f32 * (high + GAP)) * k, w * k, high * k]);
            x += w + GAP;
        }
    }
    Laid { all, names }
}

fn on([x, y, w, h]: Rect, (px, py): (f32, f32)) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

impl Choice {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        (self.open, self.pressed, self.finger, self.laid) = (None, false, None, Laid::default());
    }

    /// What a press there does; `None`: it is for the match. An empty one: it is on the ground of the choice.
    fn press(&self, at: (f32, f32)) -> Option<Option<Pick>> {
        if !on(self.laid.all, at) {
            return None;
        }
        let n = self.laid.names.iter().position(|r| on(*r, at));
        Some(n.and_then(|n| self.list.all.get(n)).map(|l| l.0))
    }
}

/// The key: it opens, or closes again. The key of the other choice changes over to that one. Where there is only one
/// thing that is said instead.
pub(crate) fn turn(r: &mut Running, who: Who, kind: Kind) {
    if r.choice.open.is_some_and(|o| o.1 == kind) {
        return r.choice.close();
    }
    let Some(list) = list(r, who, kind) else { return };
    match &list.alone {
        Some(why) if list.all.len() < 2 => crate::fade::say(r, who, &why.clone()),
        _ => {
            r.choice.close();
            (r.choice.open, r.choice.list, r.choice.of) = (Some((who, kind)), list, options::version());
            r.choice.size = (r.config.width, r.config.height);
        }
    }
}

/// One of the keys beside it.
pub(crate) fn act(r: &mut Running, who: Who, action: Action) {
    let back = matches!(action, Action::PreviousLook | Action::PreviousSize);
    match action {
        Action::NextLook | Action::PreviousLook => r.fade.ask(Asked { who, what: What::Step { back } }),
        Action::ChooseSize => turn(r, who, Kind::Sizes),
        Action::NextSize | Action::PreviousSize => {
            let Some(list) = list(r, who, Kind::Sizes) else { return };
            let n = list.all.len();
            if let (true, Some(why)) = (n < 2, &list.alone) {
                return crate::fade::say(r, who, why);
            }
            let (pick, name) = &list.all[(list.now + if back { n - 1 } else { 1 }) % n];
            if !r.choice.is_open() {
                crate::fade::say(r, who, &tr!("size-now", size = name.as_str()));
            }
            take(r, who, *pick);
        }
        _ => {}
    }
}

/// An event of the window, before the match gets it. True: it was for the choice.
pub(crate) fn event(r: &mut Running, event: &WindowEvent) -> bool {
    if let WindowEvent::CursorMoved { position, .. } = event {
        r.choice.pointer = (position.x as f32, position.y as f32);
    }
    let Some((who, _)) = r.choice.open else { return false };
    let at = match event {
        WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed && !event.repeat => {
            let leaves = matches!(event.physical_key, PhysicalKey::Code(KeyCode::Escape | KeyCode::BrowserBack));
            if leaves {
                r.choice.close();
            }
            return leaves;
        }
        WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => r.choice.pointer,
        WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => return std::mem::take(&mut r.choice.pressed),
        WindowEvent::Touch(t) if t.phase == TouchPhase::Started => (t.location.x as f32, t.location.y as f32),
        WindowEvent::Touch(t) if r.choice.finger == Some(t.id) => {
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                r.choice.finger = None;
            }
            return true;
        }
        _ => return false,
    };
    let Some(pick) = r.choice.press(at) else { return false };
    match event {
        WindowEvent::Touch(t) => r.choice.finger = Some(t.id),
        _ => r.choice.pressed = true,
    }
    if let Some(pick) = pick {
        take(r, who, pick);
    }
    true
}

/// Somebody has chosen this one. The land in 3D may still need something: then they are asked.
fn take(r: &mut Running, who: Who, pick: Pick) {
    match pick {
        Pick::Size(percent) => panel_size::choose(percent),
        Pick::Look(Look::Solid) if !home::into_3d::is_ready(&home::into_3d::games(r)) => home::into_3d::ask(r),
        Pick::Look(look) => r.fade.ask(Asked { who, what: What::This(look) }),
    }
}

/// Over the match, as long as it is open and nothing else lies there. `top`: what is at the upper edge already.
pub(crate) fn draw(r: &mut Running, view: &wgpu::TextureView, top: f32) {
    let Some((who, kind)) = r.choice.open else { return };
    let size = (r.config.width, r.config.height);
    if r.choice.of != options::version() || r.choice.size != size {
        match list(r, who, kind) {
            Some(list) => (r.choice.list, r.choice.of, r.choice.size) = (list, options::version(), size),
            None => return r.choice.close(),
        }
    }
    let wl = r.table.as_ref().is_some_and(|t| t.session.running().games().first() == Some(&wusel_match::GameId::Wl));
    paint(&mut r.choice, &r.gpu, r.format, view, size, (top, if wl { TOP_OF_WL } else { TOP }));
}

/// For a picture without a window.
pub(crate) fn picture(gpu: &Gpu, format: wgpu::TextureFormat, view: &wgpu::TextureView, size: (u32, u32), list: List) {
    let mut c = Choice { open: Some((Who::Scene, Kind::Looks)), list, ..Choice::default() };
    paint(&mut c, gpu, format, view, size, (0.0, TOP));
}

fn paint(c: &mut Choice, gpu: &Gpu, format: wgpu::TextureFormat, view: &wgpu::TextureView, size: (u32, u32), (top, least): (f32, f32)) {
    if c.pane.is_none() {
        match Pane::new(gpu, format) {
            Ok(pane) => c.pane = Some(pane),
            Err(e) => {
                log::error!("the choice of graphics cannot be drawn: {e:#}");
                return c.close();
            }
        }
    }
    let Some(pane) = &mut c.pane else { return };
    let k = signals::scale(size.1 as f32).max(1.0);
    let title = pane.text.line_width(&c.list.title, ROW);
    let wide: Vec<f32> = c.list.all.iter().map(|l| pane.text.line_width(&l.1, ROW)).collect();
    c.laid = laid(&wide, title, size.0 as f32, top.max(least * k), k);
    pane.draw(gpu, view, size, k, &c.laid, &c.list, c.pointer);
}

/// What it is drawn with.
struct Pane {
    atlas: Atlas,
    pipe: SpritePipeline,
    batch: Batch,
    text: TextRenderer,
    white: SpriteRef,
}

impl Pane {
    fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> anyhow::Result<Self> {
        let mut atlas = Atlas::new(&gpu.device);
        let pipe = SpritePipeline::new(&gpu.device, format, &atlas);
        let mut white = atlas.add(&gpu.device, &gpu.queue, 3, 3, &[255; 36], [0.0, 0.0]);
        let (u, v) = ((white.uv[0] + white.uv[2]) / 2.0, (white.uv[1] + white.uv[3]) / 2.0);
        white.uv = [u, v, u, v];
        Ok(Pane { atlas, pipe, batch: Batch::default(), text: TextRenderer::new()?, white })
    }

    #[allow(clippy::too_many_arguments)]
    fn draw(&mut self, gpu: &Gpu, target: &wgpu::TextureView, (w, h): (u32, u32), k: f32, laid: &Laid, list: &List, pointer: (f32, f32)) {
        let (dev, q) = (&gpu.device, &gpu.queue);
        let [x, y, wide, high] = laid.all;
        self.batch.clear();
        self.batch.push_rect(&self.white, laid.all, GROUND);
        let one = k.round().max(1.0);
        for r in [[x, y, wide, one], [x, y + high - one, wide, one], [x, y + one, one, high - 2.0 * one], [x + wide - one, y + one, one, high - 2.0 * one]] {
            self.batch.push_rect(&self.white, r, EDGE);
        }
        let title = [x, y + PAD * 0.75 * k, wide, LINE * k];
        self.text.draw_scaled(dev, q, &mut self.atlas, &mut self.batch, &list.title, ROW, title, Align::Center, true, k);
        for (n, (r, (_, name))) in laid.names.iter().zip(&list.all).enumerate() {
            let chosen = n == list.now;
            self.batch.push_rect(&self.white, *r, if on(*r, pointer) { POINTED } else { NAME });
            if chosen {
                let ([x, y, w, h], c, t) = (*r, CORNER * k, THICK * k);
                for (cx, cy) in [(x, y), (x + w - c, y), (x, y + h - c), (x + w - c, y + h - c)] {
                    let across = if cy > y { cy + c - t } else { cy };
                    let down = if cx > x { cx + c - t } else { cx };
                    self.batch.push_rect(&self.white, [cx, across, c, t], GOLD);
                    self.batch.push_rect(&self.white, [down, cy, t, c], GOLD);
                }
            }
            self.text.draw_scaled(dev, q, &mut self.atlas, &mut self.batch, name, if chosen { CHOSEN } else { ROW }, *r, Align::Center, true, k);
        }
        let view = Camera { center: [w as f32 / 2.0, h as f32 / 2.0], zoom: 1.0 }.matrix(w, h);
        self.pipe.prepare(dev, q, &self.batch, view);
        let mut enc = dev.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("choice of graphics"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            self.pipe.draw(&mut pass, &self.atlas, &self.batch);
        }
        q.submit([enc.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::Shown;

    fn inside(a: Rect, b: Rect) -> bool {
        a[0] >= b[0] - 0.5 && a[1] >= b[1] - 0.5 && a[0] + a[2] <= b[0] + b[2] + 0.5 && a[1] + a[3] <= b[1] + b[3] + 0.5
    }

    #[test]
    fn it_fits_into_every_window() {
        for (window, k) in [(1920.0, 1.35), (1280.0, 1.0), (360.0, 1.0), (800.0, 3.0), (3840.0, 2.7)] {
            let l = laid(&[70.0, 20.0, 74.0, 76.0], 60.0, window, 40.0, k);
            assert_eq!(l.names.len(), 4);
            assert!(l.all[0] >= 0.0 && l.all[0] + l.all[2] <= window, "{window} {k}: {l:?}");
            assert!(l.names.iter().all(|r| inside(*r, l.all)), "{window} {k}: {l:?}");
            for (n, a) in l.names.iter().enumerate() {
                assert!(l.names[..n].iter().all(|b| a[0] >= b[0] + b[2] || a[1] >= b[1] + b[3]), "{window} {k}: {l:?}");
            }
        }
        // in one row where there is room, and in several on a phone held upright
        let rows = |window: f32| laid(&[70.0, 20.0, 74.0, 76.0], 60.0, window, 40.0, 1.0).names.iter().map(|r| r[1] as i32).collect::<std::collections::BTreeSet<_>>().len();
        assert_eq!((rows(1280.0), rows(300.0)), (1, 2));
    }

    /// Whoever leaves a match with it open does not find it in the next one.
    #[test]
    fn it_ends_with_the_match() {
        let mut c = Choice { open: Some((Who::Table, Kind::Looks)), pressed: true, ..Choice::default() };
        crate::home::after::forget(&mut Default::default(), &mut c);
        assert!(!c.is_open() && !c.pressed);
    }

    #[test]
    fn a_click_takes_what_is_there() {
        let own = Pick::Look(Look::Land(Shown::Originals));
        let all = vec![(own, "II".to_string()), (Pick::Size(75), "75 %".into())];
        let mut c = Choice { list: List { all, ..List::default() }, laid: laid(&[70.0, 20.0], 60.0, 1280.0, 40.0, 1.0), ..Choice::default() };
        let middle = |r: Rect| (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        let names = c.laid.names.clone();
        assert_eq!(c.press(middle(names[0])), Some(Some(own)));
        assert_eq!(c.press(middle(names[1])), Some(Some(Pick::Size(75))));
        // beside them nothing is taken, and the match does not get it either; further away it does
        assert_eq!(c.press((c.laid.all[0] + 2.0, c.laid.all[1] + 2.0)), Some(None));
        assert_eq!(c.press((5.0, 700.0)), None);
        c.open = Some((Who::Table, Kind::Sizes));
        c.close();
        assert!(!c.is_open() && c.press(middle(names[0])).is_none());
    }
}
