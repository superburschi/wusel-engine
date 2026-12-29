//! Fingers on a touch screen, for one player.
//!
//! - tap: select, click, paint once
//! - hold still, then lift: the other click (order, pick from the map)
//! - drag: move the map, scroll a list, or paint and draw a box while a tool
//!   is in hand (`Mode`)
//! - hold still, then drag: selection box, dragging in menus; or, while somebody is selected,
//!   another order (`Touch::ring`, `crate::ring`)
//! - two fingers: pinch to zoom and move the map at the same time; where the view can be turned
//!   (`Touch::turns`) also twist to turn it, and both up or down together to tilt it
//! - tap with two fingers: cancel, in the editor undo; three: redo

use std::f32::consts::{PI, TAU};

use crate::{
    action::{Action, Context},
    device::TouchPhase,
    mapper::{Act, Phase},
};

/// What one finger does when it is dragged over the map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    MoveMap,
    /// Draw a selection box, or paint in the editor.
    Use,
    /// The editor's eraser.
    Erase,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    /// The pointer is here now.
    Point(f32, f32),
    Act(Act),
}

/// Seconds until a finger at rest is "held".
const HOLD: f64 = 0.45;
/// Several fingers that lift within this time were a tap.
const TAP: f64 = 0.5;

/// A step of `Action::TurnLeft` and `TurnRight`, as from a wheel or two fingers, in radians.
pub const TURN: f32 = PI / 12.0;
/// And one of `Action::TiltUp` and `TiltDown`.
pub const TILT: f32 = PI / 36.0;
/// Two fingers that draw nearer to each other turn a little, too: only from so many radians on they mean it.
const TWIST: f32 = 0.17;

/// What two fingers do where the view can be turned.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pair {
    /// Nobody can tell yet: where they came down, and how often each was heard of since.
    Fresh([(f32, f32); 2], [u8; 2]),
    /// They move and zoom the map. `true`: and turn it.
    Move(bool),
    Tilt,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Idle,
    /// One finger that has not moved far yet.
    Waiting,
    /// One finger in a menu, scrolling its list.
    List,
    /// One finger that was held moves over the ring of orders.
    Ring,
    /// One finger drives an action from its press to its release.
    Drag(Context, Action),
    /// Two or more fingers; `true`: they have moved.
    Several(bool),
    /// Fingers that are left over from something finished.
    Rest,
}

#[derive(Clone, Debug)]
pub struct Touch {
    fingers: Vec<(u64, f32, f32)>,
    state: State,
    start: (f32, f32),
    /// Seconds since the first finger came down, see [`Touch::pass`].
    rested: f64,
    /// The most fingers of this gesture.
    most: usize,
    spread: f32,
    middle: (f32, f32),
    pair: Pair,
    /// Which way the second finger is from the first, in radians, clockwise.
    heading: f32,
    /// The map is being moved in this context.
    moving: Option<Context>,
    contexts: Vec<Context>,
    /// Up to this many pixels a finger at rest may move.
    slop: f32,
    pub mode: Mode,
    /// A held finger that moves chooses an order from a ring instead of drawing a box. The order
    /// (`Action::Order`) comes when it lifts, wherever that is.
    pub ring: bool,
    /// The view can be turned and tilted, as that of a land in 3D: two fingers do that, too.
    pub turns: bool,
    /// Panels over the map: a finger that comes down in one of them (left, top, right, bottom)
    /// uses the menu there.
    pub panels: Vec<[f32; 4]>,
    /// Pictures in a menu that are drawn on: a finger that moves in one of them holds the
    /// pointer's button instead of scrolling.
    pub sheets: Vec<[f32; 4]>,
    /// This gesture began in a panel.
    in_panel: bool,
    /// And in a picture that is drawn on.
    in_sheet: bool,
    ignored: Vec<u64>,
}

impl Default for Touch {
    fn default() -> Self {
        Touch {
            fingers: Vec::new(),
            state: State::Idle,
            start: (0.0, 0.0),
            rested: 0.0,
            most: 0,
            spread: 0.0,
            middle: (0.0, 0.0),
            pair: Pair::Move(false),
            heading: 0.0,
            moving: None,
            contexts: Vec::new(),
            slop: 24.0,
            mode: Mode::MoveMap,
            ring: false,
            turns: false,
            panels: Vec::new(),
            sheets: Vec::new(),
            in_panel: false,
            in_sheet: false,
            ignored: Vec::new(),
        }
    }
}

fn act(context: Context, action: Action, phase: Phase, amount: f32) -> Gesture {
    Gesture::Act(Act { context, action, phase, amount })
}

impl Touch {
    /// The view's height in pixels: a finger is about 1/45 of a phone's.
    pub fn set_height(&mut self, h: f32) {
        self.slop = (h / 45.0).max(12.0);
    }

    /// This finger pressed a button on the screen: not a gesture.
    pub fn ignore(&mut self, finger: u64) {
        self.ignored.push(finger);
    }

    pub fn idle(&self) -> bool {
        self.fingers.is_empty()
    }

    /// A finger has been resting long enough: time to show what lifting it
    /// will do.
    pub fn is_held(&self) -> bool {
        self.state == State::Waiting && self.rested >= HOLD
    }

    /// Where the ring of orders is open: the place the finger came down at.
    pub fn ringing(&self) -> Option<(f32, f32)> {
        let is = self.state == State::Ring || (self.is_held() && self.may_ring());
        is.then_some(self.start)
    }

    fn may_ring(&self) -> bool {
        self.ring && self.mode == Mode::MoveMap && self.place() == Some(Context::Match)
    }

    /// Time goes by, with every picture. One that took long counts as a short one: the finger
    /// may have lifted long ago, and only nobody could look. Else a tap would become the other
    /// click wherever the machine is slow for a moment.
    pub fn pass(&mut self, seconds: f64) {
        self.rested += seconds.clamp(0.0, 0.1);
    }

    /// The context that gestures act in, of those that have any.
    fn place(&self) -> Option<Context> {
        use Context as C;
        if self.in_panel {
            return Some(C::Menu);
        }
        self.contexts.iter().copied().find(|c| matches!(c, C::Radial | C::Menu | C::Pointing | C::Match | C::Editor))
    }

    fn map(&self) -> Option<Context> {
        self.place().filter(|c| matches!(c, Context::Match | Context::Editor))
    }

    /// The contexts that count now. What was going on in another one ends.
    pub fn set_contexts(&mut self, contexts: &[Context], out: &mut Vec<Gesture>) {
        if self.contexts == contexts {
            return;
        }
        let before = self.place();
        self.contexts = contexts.to_vec();
        if before != self.place() && self.state != State::Idle {
            self.finish(out);
            self.state = State::Rest;
        }
    }

    /// End what is held.
    fn finish(&mut self, out: &mut Vec<Gesture>) {
        if let State::Drag(c, a) = self.state {
            self.state = State::Rest;
            // round menus only choose when the finger lifts
            if c != Context::Radial {
                out.push(act(c, a, Phase::Up, 0.0));
            }
        }
        if let Some(c) = self.moving.take() {
            out.push(act(c, Action::DragMap, Phase::Up, 0.0));
        }
    }

    fn tap(&self, held: bool, out: &mut Vec<Gesture>) {
        let Some(c) = self.place() else { return };
        let action = match (c, held) {
            (Context::Match, false) => Action::Select,
            (Context::Match, true) => Action::Order,
            (Context::Editor, false) if self.mode == Mode::Erase => Action::Erase,
            (Context::Editor, false) => Action::Paint,
            (Context::Editor, true) => Action::Pick,
            (Context::Radial, _) => Action::Confirm,
            (_, false) => Action::Click,
            (_, true) => Action::RightClick,
        };
        out.push(act(c, action, Phase::Down, 1.0));
        out.push(act(c, action, Phase::Up, 0.0));
    }

    fn begin(&mut self, c: Context, a: Action, out: &mut Vec<Gesture>) {
        self.state = State::Drag(c, a);
        out.push(Gesture::Point(self.start.0, self.start.1));
        out.push(act(c, a, Phase::Down, 1.0));
    }

    fn measure(&self) -> (f32, (f32, f32)) {
        match self.fingers.as_slice() {
            [a, b, ..] => ((a.1 - b.1).hypot(a.2 - b.2), ((a.1 + b.1) / 2.0, (a.2 + b.2) / 2.0)),
            [a] => (0.0, (a.1, a.2)),
            [] => (0.0, self.middle),
        }
    }

    /// From the first finger to the second.
    fn heading(&self) -> f32 {
        match self.fingers.as_slice() {
            [a, b, ..] => (b.2 - a.2).atan2(b.1 - a.1),
            _ => 0.0,
        }
    }

    /// What two fingers do that came down at `from`, as soon as that can be told.
    fn meant(&self, from: [(f32, f32); 2], heard: [u8; 2]) -> Option<Pair> {
        let [a, b, ..] = self.fingers.as_slice() else { return Some(Pair::Move(false)) };
        let ways = [(a.1 - from[0].0, a.2 - from[0].1), (b.1 - from[1].0, b.2 - from[1].1)];
        let far = ways.map(|w| w.0.hypot(w.1));
        let (most, least) = (far[0].max(far[1]), far[0].min(far[1]));
        // (they are heard of one after the other, and one that rests perhaps not at all)
        if most < self.slop || (heard.contains(&0) && heard.iter().all(|n| *n < 3)) {
            return None;
        }
        let upright = |i: usize| ways[i].1.abs() > 0.8 * far[i];
        if least > 0.4 * most {
            let together = upright(0) && upright(1) && ways[0].1 * ways[1].1 > 0.0;
            return Some(if together { Pair::Tilt } else { Pair::Move(false) });
        }
        // (one finger often begins a little before the other)
        let may_follow = upright(usize::from(far[1] > far[0])) && most < 2.5 * self.slop;
        (!may_follow).then_some(Pair::Move(false))
    }

    /// Two fingers have moved: turns the view around the place between them, if they turned. `true`: they do
    /// nothing else, or it is not clear yet.
    fn turned(&mut self, finger: u64, middle: (f32, f32), out: &mut Vec<Gesture>) -> bool {
        if !self.turns || self.fingers.len() != 2 || self.map() != Some(Context::Match) {
            return false;
        }
        let mut steps = |more: Action, less: Action, steps: f32| {
            let does = steps.abs() >= 0.02;
            if does {
                out.push(act(Context::Match, if steps > 0.0 { more } else { less }, Phase::Step, steps.abs()));
            }
            does
        };
        if let Pair::Fresh(from, heard) = &mut self.pair {
            if let Some(n) = self.fingers.iter().position(|f| f.0 == finger).and_then(|i| heard.get_mut(i)) {
                *n = n.saturating_add(1);
            }
            let (from, heard) = (*from, *heard);
            let Some(pair) = self.meant(from, heard) else { return true };
            self.pair = pair;
            self.state = State::Several(true);
            if pair == Pair::Tilt {
                self.middle = middle;
            }
        }
        match self.pair {
            Pair::Tilt => {
                if steps(Action::TiltUp, Action::TiltDown, (self.middle.1 - middle.1) / (self.slop * 1.7)) {
                    self.middle = middle;
                }
                true
            }
            Pair::Move(turns) => {
                let heading = self.heading();
                let by = (heading - self.heading + PI).rem_euclid(TAU) - PI;
                if !turns {
                    // (from there on, and not at once by all of it)
                    if by.abs() > TWIST {
                        (self.pair, self.heading) = (Pair::Move(true), heading);
                    }
                } else {
                    // The land goes with the fingers, so whoever looks at it turns the other way.
                    if steps(Action::TurnLeft, Action::TurnRight, by / TURN) {
                        self.heading = heading;
                    }
                }
                false
            }
            Pair::Fresh(..) => true,
        }
    }

    pub fn event(&mut self, finger: u64, phase: TouchPhase, x: f32, y: f32, out: &mut Vec<Gesture>) {
        if let Some(i) = self.ignored.iter().position(|f| *f == finger) {
            if matches!(phase, TouchPhase::Up | TouchPhase::Cancel) {
                self.ignored.remove(i);
            }
            return;
        }
        match phase {
            TouchPhase::Down => self.down(finger, x, y, out),
            TouchPhase::Move => {
                let Some(f) = self.fingers.iter_mut().find(|f| f.0 == finger) else { return };
                (f.1, f.2) = (x, y);
                self.moved(finger, x, y, out);
            }
            TouchPhase::Up | TouchPhase::Cancel => self.up(finger, phase == TouchPhase::Cancel, out),
        }
    }

    fn down(&mut self, finger: u64, x: f32, y: f32, out: &mut Vec<Gesture>) {
        self.fingers.retain(|f| f.0 != finger);
        self.fingers.push((finger, x, y));
        self.most = self.most.max(self.fingers.len());
        if self.fingers.len() == 1 {
            self.most = 1;
            let inside = |all: &[[f32; 4]]| all.iter().any(|p| (p[0]..p[2]).contains(&x) && (p[1]..p[3]).contains(&y));
            (self.in_panel, self.in_sheet) = (inside(&self.panels), inside(&self.sheets));
            self.state = State::Waiting;
            self.start = (x, y);
            self.middle = (x, y);
            self.rested = 0.0;
            out.push(Gesture::Point(x, y));
            return;
        }
        // a second finger ends what the first one did
        let still = matches!(self.state, State::Waiting | State::Several(false));
        if !matches!(self.state, State::Several(_)) {
            self.finish(out);
        }
        self.state = State::Several(!still);
        (self.spread, self.middle) = self.measure();
        if let [a, b, ..] = self.fingers.as_slice() {
            self.pair = Pair::Fresh([(a.1, a.2), (b.1, b.2)], [0; 2]);
            self.heading = self.heading();
        }
    }

    fn moved(&mut self, finger: u64, x: f32, y: f32, out: &mut Vec<Gesture>) {
        match self.state {
            State::Waiting => {
                if (x - self.start.0).hypot(y - self.start.1) <= self.slop {
                    return;
                }
                let held = self.rested >= HOLD;
                let Some(c) = self.place() else { return };
                if held && self.may_ring() {
                    self.state = State::Ring;
                    return self.moved(finger, x, y, out);
                }
                match (c, self.mode, held) {
                    (Context::Editor, Mode::Erase, _) => self.begin(c, Action::Erase, out),
                    // (a finger that rested first draws a box, like the held button of a mouse)
                    (Context::Editor, Mode::Use, _) | (Context::Editor, _, true) => self.begin(c, Action::Paint, out),
                    (Context::Match, Mode::Use, _) | (Context::Match, _, true) => self.begin(c, Action::Select, out),
                    (Context::Match | Context::Editor, ..) => self.begin(c, Action::DragMap, out),
                    (Context::Radial, ..) => self.state = State::Drag(c, Action::Confirm),
                    (_, _, held) if held || self.in_sheet => self.begin(c, Action::Click, out),
                    _ => self.state = State::List,
                }
                self.moved(finger, x, y, out);
            }
            State::Drag(..) | State::Ring => out.push(Gesture::Point(x, y)),
            State::List => {
                // a finger moving up scrolls the list down
                let steps = (y - self.middle.1) / (self.slop * 1.5);
                self.middle = (x, y);
                if let Some(c) = self.place()
                    && steps != 0.0
                {
                    let a = if steps > 0.0 { Action::ListUp } else { Action::ListDown };
                    out.push(act(c, a, Phase::Step, steps.abs()));
                }
            }
            State::Several(_) => {
                let (spread, middle) = self.measure();
                if self.turned(finger, middle, out) {
                    return;
                }
                let moved = self.state == State::Several(true);
                let way = (middle.0 - self.middle.0).hypot(middle.1 - self.middle.1);
                if !moved && way < self.slop && (spread - self.spread).abs() < self.slop {
                    return;
                }
                self.state = State::Several(true);
                let Some(c) = self.map() else { return };
                if self.moving.is_none() {
                    self.moving = Some(c);
                    out.push(Gesture::Point(self.middle.0, self.middle.1));
                    out.push(act(c, Action::DragMap, Phase::Down, 1.0));
                }
                // zoom around the old middle, then move it to the new one
                if self.spread > 1.0 && spread > 1.0 {
                    let steps = (spread / self.spread).ln() / 1.15f32.ln();
                    if steps.abs() >= 0.05 {
                        let a = if steps > 0.0 { Action::ZoomIn } else { Action::ZoomOut };
                        out.push(act(c, a, Phase::Step, steps.abs()));
                        self.spread = spread;
                    }
                } else {
                    self.spread = spread;
                }
                self.middle = middle;
                out.push(Gesture::Point(middle.0, middle.1));
            }
            State::Idle | State::Rest => {}
        }
    }

    fn up(&mut self, finger: u64, cancelled: bool, out: &mut Vec<Gesture>) {
        let before = self.fingers.len();
        self.fingers.retain(|f| f.0 != finger);
        if self.fingers.len() == before {
            return;
        }
        match self.state {
            State::Waiting if !cancelled => {
                out.push(Gesture::Point(self.start.0, self.start.1));
                self.tap(self.rested >= HOLD, out);
            }
            State::Ring if !cancelled => self.tap(true, out),
            State::Drag(Context::Radial, a) if !cancelled => {
                out.push(act(Context::Radial, a, Phase::Down, 1.0));
                out.push(act(Context::Radial, a, Phase::Up, 0.0));
            }
            State::Drag(..) => self.finish(out),
            State::Several(false) => {
                if self.fingers.is_empty() && !cancelled && self.rested <= TAP {
                    let action = match (self.map(), self.most) {
                        (Some(Context::Match), 2) => Some((Context::Match, Action::Cancel)),
                        (Some(Context::Editor), 2) => Some((Context::Editor, Action::Undo)),
                        (Some(Context::Editor), 3) => Some((Context::Editor, Action::Redo)),
                        _ => None,
                    };
                    if let Some((c, a)) = action {
                        out.push(act(c, a, Phase::Down, 1.0));
                        out.push(act(c, a, Phase::Up, 0.0));
                    }
                }
            }
            State::Several(true) => {
                // the fingers that stay go on moving the map from here
                (self.spread, self.middle) = self.measure();
                if let Some(c) = self.moving {
                    out.push(act(c, Action::DragMap, Phase::Up, 0.0));
                    self.moving = None;
                    if !self.fingers.is_empty() {
                        self.moving = Some(c);
                        out.push(Gesture::Point(self.middle.0, self.middle.1));
                        out.push(act(c, Action::DragMap, Phase::Down, 1.0));
                    }
                }
            }
            _ => {}
        }
        if self.fingers.is_empty() {
            self.finish(out);
            self.state = State::Idle;
        }
    }
}
