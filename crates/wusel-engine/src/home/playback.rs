// SPDX-License-Identifier: GPL-3.0-or-later

//! The bar of somebody who watches a replay or a running match, or who goes back in a match of
//! their own ([`crate::rewind`]), in all games: at the upper edge, in the look of the game below.
//! Mouse and fingers use it where it is; keys and controllers have their own for the most of it
//! ([`Timeline::contexts`]) and one to go there ([`Action::ReplayBar`]). It goes away when nobody
//! needs it, and is back when the pointer comes to its edge, a key of it is pressed or something
//! has happened.

use super::pictures::Pictures;
use super::{Look, Under, fonts, screen};
use crate::gpu::Gpu;
use crate::lab::{self, Sheet};
use crate::moments::Moment;
use crate::replay::{Control, Step, Viewer, clock};
use std::collections::HashMap;
use std::rc::Rc;
use wgpu::TextureView;
use winit::event::{ElementState, TouchPhase, WindowEvent};
use wusel_input::action::{Action, Context, Use};
use wusel_input::bindings::{Bindings, Slot};
use wusel_input::chord::Chord;
use wusel_input::device::{Event, EventKind};
use wusel_input::devices::Devices;
use wusel_input::hints::Hints;
use wusel_input::input::{Input, Out};
use wusel_input::key::{Key, Mods};
use wusel_input::kind::PadKind;
use wusel_input::mapper::{Act, Phase, key_inputs};
use wusel_match::GameId;
use wusel_match::setup::Tribe;
use wusel_portraits::Thing;
use wusel_ui::draw::Pic;
use wusel_ui::geom::Rect;
use wusel_ui::node::{self, Align, Column, Id, Len, Sign, id};
use wusel_ui::page::{Body, Cell, Entry, Item, Items, Page, Part, People, Person, Value};
use wusel_ui::render::Renderer;
use wusel_ui::screen::Room;
use wusel_ui::ui::{Ui, What};

/// What the bar is about.
pub trait Timeline {
    /// Which keys and buttons count, the most important first.
    fn contexts(&self) -> &'static [Context];
    /// The game whose land is shown; the bar looked like that of `before`.
    fn game(&self, before: Option<GameId>) -> GameId;
    /// The bar is wanted; its keys count without that, too. If not, there may be a small handle
    /// that opens it.
    fn is_open(&self) -> bool {
        true
    }
    fn open(&mut self) {}
    /// Nobody has needed it for a while, and it has gone away.
    fn gone(&mut self) {}
    fn has_handle(&self) -> bool {
        false
    }
    /// Nobody has needed it since the match was loaded: it does not come by itself.
    fn waits(&self) -> bool {
        false
    }
    /// Something else on the screen opens it: closed there is nothing of it, not even for fingers.
    fn has_strip(&self) -> bool {
        false
    }
    /// It does not go away by itself now.
    fn stays(&self) -> bool;
    /// The match stands still.
    fn stands(&self) -> bool;
    /// Where it is and how long it is, in seconds.
    fn time(&self) -> (u64, u64);
    /// The same in words, for somebody who goes to `at`; and what else there is to say about it.
    fn passed(&self, at: u64) -> String {
        clock(at)
    }
    /// How long it is, in words; and what is going on now.
    fn length(&self) -> String {
        clock(self.time().1)
    }
    fn state(&self) -> String;
    /// Others play it right now: nobody can go anywhere.
    fn is_live(&self) -> bool {
        false
    }
    /// Somebody else decides about the time: who, in words.
    fn bound(&self) -> Option<String> {
        None
    }
    /// What the line of time is for, and moments worth a look: how many seconds after the beginning,
    /// and whose colour they have.
    fn about(&self) -> String;
    fn marks(&self) -> Vec<(f32, [u8; 4])> {
        Vec::new()
    }
    /// What can be pressed, side by side.
    fn buttons(&self) -> Vec<Control>;
    /// A few things to do, below the end of the bar, while somebody has opened that.
    fn menu(&self) -> Vec<Control> {
        Vec::new()
    }
    /// And below each other, while a list is open; what it is for, and which of it counts now.
    fn list(&self) -> Vec<Control>;
    fn title(&self) -> String;
    fn is_chosen(&self, control: Control) -> bool;
    /// What is written on something, and beside it; whose number and colour it has.
    fn label(&self, control: Control) -> String;
    fn note(&self, control: Control) -> String;
    fn plate(&self, _: Control) -> Option<(u8, [u8; 4])> {
        None
    }
    /// A line below all.
    fn news(&self) -> String;
    fn press(&mut self, control: Control);
    /// What a key or button of these [`Timeline::contexts`] stands for that somebody here pressed.
    fn of_action(&self, seat: usize, action: Action) -> Option<Control>;
    fn go_to(&mut self, second: u64);
    /// Somebody here has the bar in hand now (0: with the mouse or a finger, too).
    fn hand(&mut self, _seat: usize) {}
    /// ... because they pressed the key for it.
    fn enter(&mut self) {}
    /// One step back in what is open. False: there is none, only the way to the land ([`Self::leave`]).
    fn step_back(&mut self) -> bool;
    fn leave(&mut self);
    /// Something is open that "back" closes, whoever has the bar in hand.
    fn holds(&self) -> bool;
    /// Everybody chooses something: there is nothing else to do.
    fn asks(&self) -> bool {
        false
    }
    /// Who plays which settlement from here on, while that is being chosen; and somebody has taken the
    /// `n`th of a list there.
    fn resume(&self) -> Option<Resume> {
        None
    }
    fn choose(&mut self, _id: Id, _n: usize) {}
    /// A panel beside the bar ([`crate::lab`]), and what somebody does with it.
    fn sheet(&self) -> Option<Sheet> {
        None
    }
    fn on_sheet(&mut self, _id: Id, _what: &What) {}
    /// Before every frame.
    fn tend(&mut self) {}
    /// The next click on the land is for the panel; the place as orders have it. Or: not any more.
    fn is_armed(&self) -> bool {
        false
    }
    fn put(&mut self, _at: [u16; 2]) {}
    fn put_away(&mut self) {}
}

/// Who plays on: the table.
#[derive(Clone, PartialEq)]
pub struct Resume {
    pub title: String,
    pub note: String,
    pub places: Vec<Place>,
    /// The way back, if they may; and what begins it. `false`: not yet.
    pub back: Option<String>,
    pub begin: (String, bool),
}

/// A settlement, and how it is doing.
#[derive(Clone, PartialEq)]
pub struct Place {
    pub player: u8,
    pub color: [u8; 4],
    pub name: String,
    pub tribe: String,
    /// Settlers and soldiers.
    pub numbers: Option<[u32; 2]>,
    /// The names of the teams, and which one it is in.
    pub team: Option<(Vec<String>, usize)>,
    /// Who can play it, and who does.
    pub who: (Vec<String>, usize),
    /// Whoever chooses here plays it.
    pub own: bool,
}

/// A replay, or a match that others play.
pub struct Watched<'a>(pub &'a mut Viewer);

impl Timeline for Watched<'_> {
    fn contexts(&self) -> &'static [Context] {
        &[Context::Past, Context::Replay]
    }

    fn game(&self, before: Option<GameId>) -> GameId {
        // (the whole map keeps that of the last one)
        let view = self.0.view();
        before.filter(|_| view == 0).unwrap_or_else(|| self.0.game().game_of(view.max(1)))
    }

    fn stays(&self) -> bool {
        self.0.paused() || self.0.ended()
    }

    fn stands(&self) -> bool {
        self.0.paused() || self.0.ended()
    }

    fn time(&self) -> (u64, u64) {
        self.0.time()
    }

    fn state(&self) -> String {
        self.0.state()
    }

    fn is_live(&self) -> bool {
        self.0.is_live()
    }

    fn bound(&self) -> Option<String> {
        (!self.0.may_steer()).then(|| tr!("show-only-host", name = self.0.host()))
    }

    fn about(&self) -> String {
        self.0.map.clone()
    }

    fn marks(&self) -> Vec<(f32, [u8; 4])> {
        let from = self.0.begins_at();
        let mark = |m: &Moment| Some((u64::from(m.second).checked_sub(from)? as f32, self.0.color(m.player)));
        self.0.moments.list().iter().filter_map(mark).collect()
    }

    fn buttons(&self) -> Vec<Control> {
        self.0.buttons()
    }

    fn list(&self) -> Vec<Control> {
        self.0.list()
    }

    fn title(&self) -> String {
        self.0.title()
    }

    fn is_chosen(&self, control: Control) -> bool {
        self.0.is_chosen(control)
    }

    fn label(&self, control: Control) -> String {
        self.0.label(control)
    }

    fn note(&self, control: Control) -> String {
        self.0.note(control)
    }

    fn plate(&self, control: Control) -> Option<(u8, [u8; 4])> {
        self.0.plate(control)
    }

    fn news(&self) -> String {
        self.0.along.line().unwrap_or_default().to_owned()
    }

    fn press(&mut self, control: Control) {
        self.0.press(control);
    }

    fn of_action(&self, seat: usize, action: Action) -> Option<Control> {
        self.0.of_action(seat, action)
    }

    fn go_to(&mut self, second: u64) {
        self.0.go_to(second);
    }

    fn hand(&mut self, seat: usize) {
        self.0.along.at = seat;
    }

    fn enter(&mut self) {
        if self.0.is_shared() && !self.0.along.open {
            self.0.press(Control::People);
        }
    }

    fn step_back(&mut self) -> bool {
        self.0.step_back()
    }

    fn leave(&mut self) {
        (self.0.along.at, self.0.along.open) = (0, false);
    }

    fn holds(&self) -> bool {
        self.asks() || self.0.along.open
    }

    fn asks(&self) -> bool {
        self.0.choice().is_some()
    }

    fn resume(&self) -> Option<Resume> {
        self.0.resume()
    }

    fn choose(&mut self, id: Id, n: usize) {
        for p in 1..=self.0.players() {
            if id == TEAM.at(p.into()) {
                self.0.set_team(p, n);
            } else if id == KEEPER.at(p.into()) {
                self.0.set_keeper(p, n);
            }
        }
    }
}

const PAGE: Id = id("playback");
const TEAM: Id = id("team");
const KEEPER: Id = id("keeper");
const TIME: Id = id("time");
/// What is left of it for fingers, or stands there before somebody opens it.
const HANDLE: Id = id("bar");
/// Seconds a slider has to rest before the match jumps there.
const REST: f64 = 0.15;
/// Seconds the bar stays when nobody needs it any more.
const LINGER: f64 = 4.0;
/// So near to the upper edge, in units, the pointer calls it.
const EDGE: f32 = 70.0;

pub struct Playback {
    ui: Ui,
    look: Look,
    /// Whose look that is: the game of the player whose land is shown.
    game: Option<GameId>,
    input: Input,
    /// Tells which key it is; the pages' own would press things with it.
    keys: Devices,
    paint: Renderer,
    clock: f64,
    /// Where the bar is.
    panels: Vec<Rect>,
    /// So far down it reached when it was there last.
    low: f32,
    pointer: (f32, f32),
    /// The mouse button went down there; it goes up there, too.
    pressed: bool,
    /// So much of the upper edge has something else, in pixels: how long the peace lasts.
    pub above: f32,
    /// Another window lies over the match: the bar is not there then.
    pub covered: bool,
    /// Fingers that began there.
    fingers: Vec<u64>,
    /// One of the people here steers it with keys or a controller.
    focus: Option<usize>,
    /// When somebody was there last: it is only shown then, so that more of the land is seen.
    used: f64,
    /// The size of the window.
    size: (u32, u32),
    /// Where the slider was pulled to, and when.
    goal: Option<(f32, f64)>,
    /// The page as it was made last.
    shown: Option<Shown>,
    /// Of the things in the panel: what the pictures show, and who makes them.
    things: HashMap<Pic, (Tribe, Thing)>,
    pictures: Option<Pictures>,
    /// Somebody wants to put something on the land with a key or a controller, where they point.
    puts: Vec<usize>,
}

#[derive(PartialEq)]
struct Shown {
    open: bool,
    /// There is a handle for it otherwise.
    handle: bool,
    live: bool,
    stands: bool,
    /// Everybody chooses.
    asks: bool,
    passed: String,
    whole: String,
    state: String,
    about: String,
    above: u32,
    at: u64,
    length: u64,
    /// The time can be changed; if not: why.
    steers: Result<(), String>,
    buttons: Vec<Row>,
    marks: Vec<(f32, [u8; 4])>,
    menu: Vec<Row>,
    title: String,
    list: Vec<Row>,
    /// What somebody else has just done.
    news: String,
    sheet: Option<Sheet>,
    resume: Option<Resume>,
}

#[derive(PartialEq)]
struct Row {
    control: Control,
    name: String,
    note: String,
    /// What it does, and its key.
    help: String,
    chosen: bool,
    /// Number and colour of a settlement.
    plate: Option<(u8, [u8; 4])>,
}

fn id_of(c: Control) -> Id {
    match c {
        Control::Slower => id("slower"),
        Control::Pause => id("pause"),
        Control::Faster => id("faster"),
        Control::Pace => id("pace"),
        Control::View(i) => id("view").at(i.into()),
        Control::Look(p) => id("look").at(p.into()),
        Control::PlayOn => id("play-on"),
        Control::Seat(p) => id("seat").at(p.into()),
        Control::Start => id("start"),
        Control::Cancel => id("cancel"),
        Control::People => id("people"),
        Control::With(who) => id("with").at(who.machine as usize * 16 + usize::from(who.local)),
        Control::Own => id("own"),
        Control::Steer => id("steer"),
        Control::Code => id("code"),
        Control::Statistics => id("statistics"),
        Control::By(step, forth) => id(match (step, forth) {
            (Step::Tick, false) => "step-back",
            (Step::Tick, true) => "step-forward",
            (Step::Second, false) => "second-back",
            (Step::Second, true) => "second-forward",
            (Step::Ten, false) => "ten-back",
            (Step::Ten, true) => "ten-forward",
            (Step::Minute, false) => "minute-back",
            (Step::Minute, true) => "minute-forward",
            (Step::Minutes, false) => "minutes-back",
            (Step::Minutes, true) => "minutes-forward",
        }),
        Control::Cheats => id("cheats"),
        Control::Win => id("win"),
        Control::Lose => id("lose"),
        Control::Sight => id("sight"),
        Control::Present => id("present"),
        Control::Ways => id("ways"),
        Control::Way(n) => id("way").at(n),
        Control::Lab => id("lab"),
        Control::Film => id("film"),
    }
}

fn sign_of(c: Control, stands: bool) -> Option<Sign> {
    Some(match c {
        Control::With(_) | Control::People => Sign::Person,
        Control::Steer => Sign::Lock,
        Control::Pause if stands => Sign::Play,
        Control::Pause => Sign::Pause,
        Control::View(_) => Sign::Eye,
        Control::Look(0) => Sign::Globe,
        Control::By(Step::Tick, false) => Sign::Left,
        Control::By(Step::Tick, true) => Sign::Right,
        Control::Ways => Sign::Layers,
        Control::Film => Sign::Frame,
        _ => return None,
    })
}

/// What stands on it, if that is shorter than what it is called.
fn face_of(c: Control) -> Option<&'static str> {
    Some(match c {
        Control::Slower => "−",
        Control::Faster => "+",
        _ => return None,
    })
}

/// The key somebody can press instead.
fn action_of(c: Control) -> Option<Action> {
    Some(match c {
        Control::Slower => Action::Slower,
        Control::Pause => Action::Pause,
        Control::Faster => Action::Faster,
        Control::View(_) => Action::OtherView,
        Control::People => Action::ReplayBar,
        Control::Film => Action::Film,
        Control::By(step, forth) => match (step, forth) {
            (Step::Tick, false) => Action::StepBack,
            (Step::Tick, true) => Action::StepForward,
            (Step::Second, false) => Action::SecondBack,
            (Step::Second, true) => Action::SecondForward,
            (Step::Ten, false) => Action::TenBack,
            (Step::Ten, true) => Action::TenForward,
            (Step::Minute, false) => Action::MinuteBack,
            (Step::Minute, true) => Action::MinuteForward,
            (Step::Minutes, false) => Action::JumpBack,
            (Step::Minutes, true) => Action::JumpForward,
        },
        Control::Present => Action::Present,
        Control::Lab => Action::TryThings,
        _ => return None,
    })
}

/// What a key stands for in `c`. The menu does not ask which other keys are down.
fn meant(bindings: &Bindings, c: Context, key: Key, ch: Option<char>, mods: Mods) -> Vec<(Action, Use, Chord)> {
    let mods = if c == Context::Menu { Mods::NONE } else { mods };
    bindings.find(c, &key_inputs(key, ch), mods, &[])
}

/// All there is to press.
fn all_of(v: &dyn Timeline) -> Vec<Control> {
    v.list().into_iter().chain(v.menu()).chain(v.buttons()).collect()
}

impl Playback {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let size = screen((1280, 720));
        let look = Look::new(size.unit(), Under::default());
        let mut ui = Ui::new(look.skin.clone(), fonts(), size);
        ui.language = crate::tr::language();
        let bindings = super::controls::of_pages(&super::controls::Keys::new().changes);
        Self {
            ui,
            look,
            game: None,
            input: Input::new(Devices::simulated(), bindings, crate::touch::is_phone()),
            keys: Devices::simulated(),
            paint: Renderer::new(&gpu.device, format),
            clock: 0.0,
            panels: Vec::new(),
            low: 0.0,
            pointer: (-1.0, -1.0),
            pressed: false,
            above: 0.0,
            covered: false,
            fingers: Vec::new(),
            focus: None,
            used: 0.0,
            size: (1280, 720),
            goal: None,
            shown: None,
            things: HashMap::new(),
            pictures: None,
            puts: Vec::new(),
        }
    }

    fn is_over(&self, (x, y): (f32, f32)) -> bool {
        self.panels.iter().any(|p| x >= p.x && x < p.right() && y >= p.y && y < p.bottom())
    }

    /// The system's pointer is on the bar.
    pub fn has_pointer(&self) -> bool {
        self.pressed || self.is_over(self.pointer)
    }

    /// The pointer is where the bar would be.
    fn is_near(&self) -> bool {
        let (x, y) = self.pointer;
        let (wide, unit) = (self.size.0 as f32, self.ui.screen().unit());
        // (the corners have buttons of the games, and their small maps)
        (0.0..self.above + EDGE * unit).contains(&y) && (x - wide / 2.0).abs() < (wide * 0.3).min(620.0 * unit)
    }

    /// So far to the right and down it reaches, in pixels of the window.
    pub fn reach(&self) -> [f32; 2] {
        let most = |of: fn(&Rect) -> f32| self.panels.iter().map(of).fold(0.0, f32::max);
        [most(Rect::right), most(Rect::bottom)]
    }

    /// So far down, in pixels, it reaches in the middle of the upper edge. While it hides because
    /// nobody needs it, its place is kept: what stands below does not run away from the pointer.
    pub fn lower(&self) -> f32 {
        let middle = self.size.0 as f32 / 2.0;
        let now = self.panels.iter().filter(|p| p.x <= middle && p.right() >= middle).map(Rect::bottom).fold(0.0, f32::max);
        if now > 0.0 { now } else { self.low }
    }

    /// What it takes of a window that leaves so many units free above itself, in pixels.
    pub fn takes(&self, free: f32) -> u32 {
        (self.lower() - free * self.ui.screen().unit()).max(0.0).ceil() as u32
    }

    /// Where the panel at its side begins, if it is there.
    pub fn side(&self) -> Option<f32> {
        let middle = self.size.0 as f32 / 2.0;
        self.panels.iter().map(|p| p.x).filter(|x| *x > middle).reduce(f32::min)
    }

    /// For fingers it is always there, open or as a handle, and has the time on it: no other clock has
    /// to tell it. (With a mouse it comes and goes.)
    pub fn tells_time(&self) -> bool {
        self.ui.screen().touch && self.shown.is_some()
    }

    /// What the buttons of a controller mean before anything else, for one of the people here.
    pub fn contexts(&self, v: &dyn Timeline, seat: usize) -> &'static [Context] {
        // (while everybody chooses, there is nothing else to do)
        if self.focus == Some(seat) || v.asks() {
            &[Context::Menu]
        } else if v.is_armed() {
            &[Context::Lab, Context::Past]
        } else {
            v.contexts()
        }
    }

    /// There is nothing of it on the screen.
    fn hide(&mut self) {
        (self.shown, self.focus, self.goal, self.pressed) = (None, None, None, false);
        self.panels.clear();
        self.low = 0.0;
        self.fingers.clear();
    }

    /// Whether the event was for the bar alone. `typing`: letters go to somebody else now.
    pub fn window_event(&mut self, v: &mut dyn Timeline, event: &WindowEvent, typing: bool) -> bool {
        let ours = match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = (position.x as f32, position.y as f32);
                self.pressed
            }
            WindowEvent::CursorLeft { .. } => {
                self.pointer = (-1.0, -1.0);
                false
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, .. } => {
                self.pressed = self.is_over(self.pointer);
                self.focus = None;
                v.hand(0);
                self.pressed
            }
            WindowEvent::MouseInput { .. } => std::mem::take(&mut self.pressed),
            WindowEvent::MouseWheel { .. } if !self.is_over(self.pointer) => return false,
            WindowEvent::MouseWheel { .. } => true,
            WindowEvent::Touch(t) => {
                let at = (t.location.x as f32, t.location.y as f32);
                if t.phase == TouchPhase::Started && self.is_over(at) {
                    self.fingers.push(t.id);
                }
                let ours = self.fingers.contains(&t.id);
                if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    self.fingers.retain(|f| *f != t.id);
                }
                self.focus = None;
                v.hand(0);
                if !ours {
                    return false;
                }
                true
            }
            WindowEvent::KeyboardInput { .. } if !typing => return self.key(v, event),
            // (which keys are held down has to be right afterwards)
            WindowEvent::KeyboardInput { .. } | WindowEvent::Focused(_) => {
                self.keys.window_event(event);
                self.keys.poll();
                false
            }
            _ => false,
        };
        if self.shown.is_some() {
            self.input.devices.window_event(event);
        }
        ours
    }

    /// A key: whether it was for the bar.
    fn key(&mut self, v: &mut dyn Timeline, event: &WindowEvent) -> bool {
        self.keys.window_event(event);
        let mut ours = false;
        for Event { kind, .. } in self.keys.poll() {
            let EventKind::Key { key, ch, down, repeat } = kind else { continue };
            let mods = Mods::ALL.into_iter().map(|(m, _)| m).filter(|m| self.keys.holds(*m)).fold(Mods::NONE, Mods::with);
            let find = |c: Context| meant(&self.input.player(0).bindings, c, key, ch, mods);
            let armed: &[Context] = if v.is_armed() { &[Context::Lab] } else { &[] };
            let own = armed.iter().chain(v.contexts()).find_map(|c| find(*c).first().map(|f| (*c, f.0, f.1)));
            // (a key held down goes on and on through the time, but does not switch things)
            let repeats = own.is_some_and(|(_, _, usage)| usage == Use::Repeat);
            // (with the bar in hand the arrows and the like are for it; everything else goes on)
            let of_menu = find(Context::Menu).first().map(|f| (Context::Menu, f.0));
            let holds = self.focus.is_some() || v.asks();
            let of_menu = of_menu.filter(|(_, a)| holds || *a == Action::Back && v.holds());
            let Some((context, action)) = of_menu.or(own.map(|o| (o.0, o.1))) else { continue };
            ours = true;
            if !holds && context == Context::Menu {
                if down && !repeat {
                    self.close(v);
                }
                continue;
            }
            if down && !(repeat && context != Context::Menu && !repeats) {
                let phase = if repeat { Phase::Repeat } else { Phase::Down };
                self.act(v, 0, &Act { context, action, phase, amount: 1.0 }, Hints::Keys);
            } else if !down && context == Context::Menu {
                self.act(v, 0, &Act { context, action, phase: Phase::Up, amount: 0.0 }, Hints::Keys);
            }
        }
        ours
    }

    /// What somebody does with a controller in the [`Self::contexts`].
    pub fn pad(&mut self, v: &mut dyn Timeline, seat: usize, act: &Act) {
        self.act(v, seat, act, Hints::Pad(PadKind::default()));
    }

    fn act(&mut self, v: &mut dyn Timeline, seat: usize, act: &Act, hints: Hints) {
        self.used = self.clock;
        if act.context == Context::Menu {
            // (several people here choose one after the other: whoever does something has the bar)
            if self.focus != Some(seat) && act.phase == Phase::Down {
                return self.hold(v, seat, hints);
            }
            self.ui.take(0, &Out::Hints(hints));
            self.ui.take(0, &Out::Act(*act));
            return;
        }
        if !matches!(act.phase, Phase::Down | Phase::Repeat) {
            return;
        }
        match act.action {
            Action::PutHere => self.puts.push(seat),
            Action::PutAway => v.put_away(),
            Action::ReplayBar if self.focus == Some(seat) => self.close(v),
            Action::ReplayBar => {
                v.enter();
                self.hold(v, seat, hints);
            }
            action => {
                if let Some(c) = v.of_action(seat, action) {
                    v.press(c);
                }
            }
        }
    }

    /// Who has pressed a key to put something where they point, since this was asked last.
    pub fn take_puts(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.puts)
    }

    /// One of the people here has the bar in hand now.
    fn hold(&mut self, v: &mut dyn Timeline, seat: usize, hints: Hints) {
        self.focus = Some(seat);
        v.hand(seat);
        self.ui.join(0);
        self.ui.take(0, &Out::Hints(hints));
        let buttons = v.buttons();
        let first = v.list().first().or(buttons.iter().find(|c| **c == Control::Pause)).or(buttons.first()).copied();
        // (the page follows with the next frame)
        self.show(v);
        if let Some(c) = first {
            self.ui.focus(0, id_of(c), 0);
        }
    }

    /// For scripts: press what has this name, shown or not. `n`: of several with the same one.
    /// False: there is no such thing.
    pub fn press(&mut self, v: &mut dyn Timeline, name: &str, n: Option<usize>) -> bool {
        let wanted = n.map_or(id(name), |n| id(name).at(n));
        self.used = self.clock;
        if wanted == HANDLE {
            v.open();
            return true;
        }
        if let Some(c) = all_of(v).into_iter().find(|c| id_of(*c) == wanted) {
            v.press(c);
            return true;
        }
        v.on_sheet(wanted, &What::Press);
        name.starts_with("lab-")
    }

    /// One step back: at last to the land.
    fn close(&mut self, v: &mut dyn Timeline) {
        if !v.step_back() {
            self.focus = None;
            v.leave();
        }
    }

    /// Before the frame of the match. (Whatever lies over the match has the place alone.)
    pub fn frame(&mut self, v: &mut dyn Timeline, dt: f32, size: (u32, u32)) {
        self.clock += f64::from(dt);
        self.size = size;
        // (fingers have no key for it, and some games no button to pause either)
        if !v.is_open() && (v.has_strip() || !v.has_handle() && !self.ui.screen().touch) {
            return self.hide();
        }
        if screen(size) != self.ui.screen() {
            self.ui.set_screen(screen(size));
        }
        if v.waits() && !self.has_pointer() && self.fingers.is_empty() && !self.is_near() && self.focus.is_none() {
            self.used = self.clock - 2.0 * LINGER;
        }
        v.tend();
        if self.covered {
            let low = self.low;
            self.hide();
            self.low = low;
            return;
        }
        let game = v.game(self.game);
        let unit = self.ui.screen().unit();
        if self.game != Some(game) || self.look.next(unit, Under::default()).is_some() {
            (self.game, self.look) = (Some(game), Look::over(game, unit));
            self.ui.wear(self.look.skin.clone());
        }
        for e in self.ui.run(&mut self.input, self.clock) {
            match e.what {
                What::Press if e.id == HANDLE => {
                    v.open();
                    self.used = self.clock;
                }
                What::Slide(to) if e.id == TIME => self.goal = Some((to, self.clock)),
                What::Back => self.close(v),
                What::Choose(n) if v.asks() => v.choose(e.id, n),
                what => match all_of(v).into_iter().find(|c| id_of(*c) == e.id) {
                    Some(c) if what == What::Press => v.press(c),
                    Some(_) => {}
                    None => v.on_sheet(e.id, &what),
                },
            }
        }
        // (going there takes a moment: the match is computed from its last known state)
        if let Some((to, _)) = self.goal.filter(|(_, at)| self.clock - at > REST && !self.pressed) {
            self.goal = None;
            v.go_to(to as u64);
        }
        self.show(v);
        if v.is_open() && self.shown.as_ref().is_some_and(|s| !s.open) {
            v.gone();
        }
        self.ui.take_sounds();
        for pic in self.ui.take_wanted() {
            if let Some((tribe, thing)) = self.things.get(&pic) {
                self.pictures.get_or_insert_default().want_thing(pic, *tribe, thing.clone());
            }
        }
        self.panels = self.ui.panels();
        self.low = self.lower();
    }

    /// What a button does, with the key that does the same.
    fn help(&self, v: &dyn Timeline, c: Control, name: &str) -> String {
        let bindings = &self.input.player(0).bindings;
        let chords = action_of(c).into_iter().flat_map(|a| v.contexts().iter().flat_map(move |c| bindings.chords(*c, a)));
        match chords.into_iter().find(|c| Slot::of(c) == Slot::KeysAndMouse) {
            Some(key) => format!("{name} ({})", key.label(self.keys.labels(), PadKind::default())),
            None => name.to_owned(),
        }
    }

    fn show(&mut self, v: &dyn Timeline) {
        let (at, length) = v.time();
        let at = self.goal.map_or(at, |(to, _)| to as u64);
        let (list, news) = (v.list(), v.news());
        let touch = self.ui.screen().touch;
        let menu = v.menu();
        let stays = v.stays() || !list.is_empty() || !menu.is_empty() || !news.is_empty() || self.focus.is_some() || self.goal.is_some();
        if self.has_pointer() || !self.fingers.is_empty() || self.is_near() || stays {
            self.used = self.clock;
        }
        let open = v.is_open() && self.clock - self.used < LINGER;
        let handle = touch || v.has_handle();
        let row = |c: Control| {
            let name = v.label(c);
            let help = if c == Control::Pace { tr!("replay-usual-speed") } else { self.help(v, c, &name) };
            Row { control: c, help, name: face_of(c).map_or(name, str::to_owned), note: v.note(c), chosen: v.is_chosen(c), plate: v.plate(c) }
        };
        let now = Shown {
            open,
            handle,
            live: v.is_live(),
            stands: v.stands(),
            asks: v.asks(),
            // (the numbers do not change where nobody sees them)
            passed: if open || handle { v.passed(at) } else { String::new() },
            whole: if open && !v.is_live() { v.length() } else { String::new() },
            state: if open { v.state() } else { String::new() },
            about: v.about(),
            above: (self.above / self.ui.screen().unit()).ceil() as u32,
            at: if open { at } else { 0 },
            length: if open { length } else { 0 },
            steers: v.bound().map_or(Ok(()), Err),
            buttons: v.buttons().into_iter().filter(|_| open).map(row).collect(),
            marks: if open { v.marks() } else { Vec::new() },
            menu: menu.into_iter().filter(|_| open).map(row).collect(),
            title: if list.is_empty() || !open { String::new() } else { v.title() },
            list: list.into_iter().filter(|_| open).map(row).collect(),
            news,
            sheet: v.sheet().filter(|_| open),
            resume: v.resume(),
        };
        if self.shown.as_ref() == Some(&now) {
            return;
        }
        let page = page_of(&now);
        for row in now.sheet.iter().flat_map(|s| &s.rows) {
            if let lab::Row::Things(tribe, all) = row {
                self.things.extend(all.iter().map(|(_, _, look, _)| (pic_of(*tribe, look), (*tribe, look.clone()))));
            }
        }
        self.shown = Some(now);
        if self.ui.page().is_none() { self.ui.open(page) } else { self.ui.set(PAGE, page) }
    }

    pub fn render(&mut self, gpu: &Gpu, target: &TextureView, size: (u32, u32)) {
        // (everything else is there, and this is no part of it)
        crate::filming::take(gpu, target);
        if self.shown.is_none() {
            return;
        }
        self.ui.calm = crate::simple::on();
        for (pic, i) in self.pictures.iter_mut().flat_map(Pictures::take) {
            self.ui.picture(pic, i.w as f32, i.h as f32);
            self.paint.set(&gpu.device, &gpu.queue, pic, i.w, i.h, &i.rgba);
        }
        let mut list = self.ui.paint(self.clock).list.clone();
        self.look.skin.alive(&mut list, self.clock, self.ui.calm);
        self.paint.take_from(&gpu.device, &gpu.queue, &mut self.ui);
        self.paint.prepare(&gpu.device, &gpu.queue, size, &list, self.ui.fonts());
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("playback"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            self.paint.draw(&mut pass);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

fn item(r: &Row, stands: bool) -> Item {
    let badge = if let Control::People | Control::Ways = r.control { r.note.as_str() } else { "" };
    let note = if badge.is_empty() { r.note.as_str() } else { "" };
    let (sign, help) = (sign_of(r.control, stands), r.help.as_str().into());
    // (the number changes, and nothing beside it moves)
    let place = (r.control == Control::Pace).then_some((92.0, 0.0));
    Item { sign, help, place, note: note.into(), badge: badge.into(), ..Item::new(id_of(r.control), &r.name) }
}

/// A settlement: its number and colour, whose it is, and what else there is to say.
fn person(r: &Row) -> Person {
    let first = match (r.plate, sign_of(r.control, false)) {
        (Some((number, color)), _) => Cell::Place { number: number.into(), color },
        (None, Some(sign)) => Cell::Sign(sign),
        (None, None) => Cell::Empty,
    };
    let cells = vec![first, Cell::Name(r.name.as_str().into()), Cell::Note(r.note.as_str().into())];
    Person { id: id_of(r.control), seat: r.chosen.then_some(0), who: Default::default(), cells, under: None }
}

/// The table of who plays on, in a window of its own.
fn page_of_resume(r: &Resume, news: &str) -> Page {
    let column = |title: String, w: Len, least: f32, align: f32, drop: u8| Column { title: title.into(), w, least, align, drop, above: false };
    let teams = r.places.iter().any(|p| p.team.is_some());
    let mut columns = vec![
        column(String::new(), Len::Units(56.0), 56.0, 0.0, 0),
        column(tr!("again-settlement"), Len::Fill(1.0), 200.0, 0.0, 0),
        column(tr!("again-tribe"), Len::Units(150.0), 130.0, 0.0, 3),
        column(tr!("again-settlers"), Len::Units(110.0), 90.0, 1.0, 2),
        column(tr!("again-soldiers"), Len::Units(110.0), 90.0, 1.0, 1),
    ];
    columns.extend(teams.then(|| column(tr!("again-team"), Len::Units(130.0), 110.0, 0.0, 0)));
    columns.push(column(tr!("again-who"), Len::Units(330.0), 250.0, 0.0, 0));
    let mut choices = Vec::new();
    let mut choice = |id: Id, (names, at): &(Vec<String>, usize)| {
        let name: Rc<str> = names.get(*at).map_or("", String::as_str).into();
        if names.len() < 2 {
            return Cell::Name(name);
        }
        choices.push(Entry::new(id, "", "", Value::Choice { names: names.iter().map(|n| n.as_str().into()).collect(), at: *at }));
        Cell::Press { id, name, help: "".into() }
    };
    let mut row = |p: &Place| {
        let number = |n: usize| p.numbers.map_or(Cell::Empty, |all| Cell::Note(all[n].to_string().into()));
        let at = usize::from(p.player);
        let mut cells = vec![Cell::Place { number: at, color: p.color }, Cell::Name(p.name.as_str().into()), Cell::Note(p.tribe.as_str().into()), number(0), number(1)];
        cells.extend(teams.then(|| p.team.as_ref().map_or(Cell::Empty, |t| choice(TEAM.at(at), t))));
        cells.push(choice(KEEPER.at(at), &p.who));
        Person { id: id_of(Control::Seat(p.player)), seat: p.own.then_some(0), who: Default::default(), cells, under: None }
    };
    let back = r.back.iter().map(|name| Item::new(id_of(Control::Cancel), name));
    let begin = Item { locked: !r.begin.1, ..Item::new(id_of(Control::Start), &r.begin.0) };
    let page = Page { note: r.note.as_str().into(), ..Page::new(PAGE, "land", &r.title) };
    let rows = r.places.iter().map(&mut row).collect();
    let page = page.with("resume", Body::People(People { id: id("resume"), columns, rows })).with("choices", Body::Options(choices.into()));
    let page = page.with("foot", Body::Items(Items::new("foot", back.chain([begin]).collect())));
    if news.is_empty() { page } else { page.with("news", Body::Story { title: "".into(), text: news.into(), pic: None }) }
}

fn page_of(now: &Shown) -> Page {
    if let Some(r) = &now.resume {
        return page_of_resume(r, &now.news);
    }
    let mut page = Page::new(PAGE, "land", &now.title);
    if now.above > 0 {
        let above = Item { place: Some((0.0, now.above as f32)), ..Item::default() };
        page = page.with("above", Body::Items(Items::new("above", vec![above])));
    }
    if !now.open {
        if now.handle {
            let handle = Item { sign: Some(Sign::Down), help: tr!("replay-bar").as_str().into(), ..Item::new(HANDLE, &now.passed) };
            page = page.with("fold", Body::Items(Items::new("fold", vec![handle])));
        }
        return page;
    }
    let people = |id_: &str, rows: Vec<Person>| Body::People(People { id: id(id_), columns: Vec::new(), rows });
    let is_apart = |c: Control| matches!(c, Control::PlayOn | Control::People | Control::Ways | Control::Cheats | Control::Present | Control::Statistics | Control::Film);
    let is_pace = |c: Control| matches!(c, Control::Slower | Control::Pace | Control::Faster);
    let (whose, buttons): (Vec<&Row>, Vec<&Row>) = now.buttons.iter().partition(|r| matches!(r.control, Control::Look(_)));
    let (more, play): (Vec<&Row>, Vec<&Row>) = buttons.into_iter().partition(|r| is_apart(r.control));
    let (pace, play): (Vec<&Row>, Vec<&Row>) = play.into_iter().partition(|r| is_pace(r.control));
    for (slot, all) in [("play", play), ("pace", pace), ("more", more), ("menu", now.menu.iter().collect())] {
        if !all.is_empty() {
            let chosen = if slot == "menu" { all.iter().position(|r| r.chosen) } else { None };
            let all = all.into_iter().map(|r| item(r, now.stands)).collect();
            page = page.with(slot, Body::Items(Items { chosen, ..Items::new(slot, all) }));
        }
    }
    if !whose.is_empty() {
        page = page.with("whose", people("whose", whose.into_iter().map(person).collect()));
    }
    let passed = if now.whole.is_empty() { now.passed.clone() } else { format!("{} / {}", now.passed, now.whole) };
    page = page.with("state", Body::Story { title: passed.into(), text: now.state.as_str().into(), pic: None });
    if !now.live {
        let slider = Value::Slider { v: now.at as f32, from: 0.0, to: now.length.max(1) as f32, step: 1.0, unit: "".into() };
        let help = now.steers.as_ref().err().unwrap_or(&now.about);
        let time = Entry { off: now.asks || now.steers.is_err(), ..Entry::new(TIME, &now.about, help, slider) };
        page.marks.push((TIME, now.marks.as_slice().into()));
        page = page.with("time", Body::Options([time].into()));
    }
    if !now.title.is_empty() {
        let settlements = now.list.iter().all(|r| r.plate.is_some());
        let chosen = now.list.iter().position(|r| r.chosen);
        let rows = || now.list.iter().map(|r| Item { help: "".into(), ..item(r, now.stands) }).collect();
        page = page.with("seats", match settlements {
            true => people("seats", now.list.iter().map(person).collect()),
            false => Body::Items(Items { chosen, ..Items::new("seats", rows()) }),
        });
    }
    if !now.news.is_empty() {
        page = page.with("news", Body::Story { title: "".into(), text: now.news.as_str().into(), pic: None });
    }
    for row in now.sheet.iter().flat_map(|s| &s.rows) {
        let (slot, body) = part_of(row);
        page = page.with(slot, body);
    }
    if let Some(s) = &now.sheet {
        page.parts.push(Part { slot: "beside", body: Body::Story { title: s.title.as_str().into(), text: s.note.as_str().into(), pic: None } });
    }
    page
}

fn pic_of(tribe: Tribe, look: &Thing) -> Pic {
    id(&format!("thing:{:?}:{}:{look:?}", tribe.game, tribe.number))
}

/// A line of the panel beside the bar.
fn part_of(row: &lab::Row) -> (&'static str, Body) {
    let item = |b: &lab::Button| Item { sign: b.sign, note: b.note.as_str().into(), ..Item::new(b.id, &b.name) };
    let items = |name: &str, all: &[lab::Button]| {
        let chosen = all.iter().position(|b| b.on);
        Body::Items(Items { chosen, ..Items::new(name, all.iter().map(item).collect()) })
    };
    match row {
        lab::Row::Choose(all) => ("drawer", items("lab-choose", all)),
        lab::Row::Acts(all) => ("act", items("lab-acts", all)),
        lab::Row::Players(all) => {
            let one = |(id, number, color, name, on): &(Id, u8, [u8; 4], String, bool)| {
                let cells = vec![Cell::Place { number: usize::from(*number), color: *color }, Cell::Name(name.as_str().into())];
                Person { id: *id, seat: on.then_some(0), who: Default::default(), cells, under: None }
            };
            ("owner", Body::People(People { id: id("lab-owner"), columns: Vec::new(), rows: all.iter().map(one).collect() }))
        }
        lab::Row::Things(tribe, all) => {
            let one = |(id, name, look, _): &(Id, String, Thing, bool)| Item { pic: Some(pic_of(*tribe, look)), help: name.as_str().into(), ..Item::new(*id, name) };
            let chosen = all.iter().position(|t| t.3);
            ("kind", Body::Items(Items { chosen, ..Items::new("lab-things", all.iter().map(one).collect()) }))
        }
        lab::Row::Set(id, name, value) => {
            let value = match value {
                lab::Value::Switch(on) => Value::Switch(*on),
                lab::Value::Choice(names, at) => Value::Choice { names: names.iter().map(|n| n.as_str().into()).collect(), at: *at },
                lab::Value::Slider { v, from, to, unit } => Value::Slider { v: *v, from: *from, to: *to, step: 1.0, unit: unit.as_str().into() },
            };
            let entry = Entry::new(*id, name, "", value);
            ("set", Body::Options([entry].into()))
        }
        lab::Row::Chart(chart, who) => {
            let (chart, who) = (chart.clone(), who.clone());
            let draw = move |_: &Room| {
                let one = |(number, color, name): &(usize, [u8; 4], String)| {
                    let disc = node::disc(*color, *number).width(Len::Units(30.0)).height(Len::Units(30.0));
                    node::row(vec![disc, node::note(name).lines(2)]).gap(8.0).align(Align::Start, Align::Center)
                };
                let chart = node::chart(chart.clone()).height(Len::Units(230.0)).wide();
                node::column(std::iter::once(chart).chain(who.iter().map(one)).collect()).gap(6.0).wide()
            };
            ("chart", Body::Own(Rc::new(draw)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wusel_input::action::Actions;
    use wusel_input::defaults::{Game, Profile};

    #[test]
    fn keys_with_others_held() {
        let bindings = Bindings::new(Profile::new(Game::S4), &Actions::new());
        let of = |key, mods| meant(&bindings, Context::Replay, key, None, mods).first().map(|f| f.0);
        assert_eq!([of(Key::KeyR, Mods::SHIFT), of(Key::KeyR, Mods::NONE)], [Some(Action::Film), None]);
        assert_eq!([of(Key::Space, Mods::NONE), of(Key::Space, Mods::SHIFT)], [Some(Action::Pause); 2]);
    }
}
