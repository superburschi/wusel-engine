// SPDX-License-Identifier: GPL-3.0-or-later

//! From a replay into a match that goes on from there, and back again, alone or with all who watch
//! together (`wusel_net::again`): the settlements to choose from, and what takes over the screen.

use crate::Running;
use crate::home::playback::{Place, Resume};
use crate::online;
use crate::replay::{self, Control, Parent, Viewer, Way};
use crate::rooms::{Room, begin};
use crate::session::Session;
use crate::table::Seat;
use anyhow::{Context, Result};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use winit::event_loop::ActiveEventLoop;
use wusel_match::Match;
use wusel_match::ai::{self, Computer};
use wusel_match::chronicle::{Number, Sample};
use wusel_match::setup::{Device, Keeper, Problem, Setup, Show, Wish};
use wusel_net::lobby::{HOST, HostLobby};
use wusel_net::show::{Ask, Who};
use wusel_net::transport::DynLink;

/// A room that is being opened.
type Opening = Receiver<Result<HostLobby<DynLink>>>;

/// What a [`Viewer`] knows of the choice.
#[derive(Default)]
pub struct Choice {
    /// Whoever watches alone chooses here; those in a room do it in the room's set-up.
    alone: Option<Box<Setup>>,
    /// What was chosen when they last played on from here.
    last: Option<Box<Setup>>,
    /// Somebody wants to; it begins as soon as the picture is where the clock is.
    wanted: bool,
    /// Those who watch alone want to begin; a host does without those who are not ready.
    begins: bool,
    /// Others are to come, and they need a door.
    opening: Option<Opening>,
    /// How the settlements are doing, at which tick.
    numbers: Option<(u32, Vec<Sample>)>,
    /// The match went on from here.
    from: u32,
}

/// Who has a settlement that nobody plays who chooses.
enum Keeps {
    Computer(Computer),
    Open,
    Nobody,
}

fn is_same(a: &Computer, b: &Computer) -> bool {
    (&a.ai, a.level) == (&b.ai, b.level)
}

/// What comes after a session that is over.
pub enum Next {
    Go(Go),
    /// The replay is still on its way: the menu shows how far it is.
    Wait(Room),
}

pub struct Go {
    pub session: Session,
    /// Of Settlers IV.
    pub texture_set: u32,
    pub title: String,
    /// What the people at this screen have.
    places: Vec<Option<u8>>,
}

impl Go {
    fn on(v: Box<Viewer>) -> Go {
        let (texture_set, title, places) = (v.texture_set, v.map.clone(), vec![None; v.views.len()]);
        Go { session: Session::Replay(v), texture_set, title, places }
    }

    /// The people of this screen, `people`, as they are in it.
    pub fn seats(&self, people: &[Seat]) -> Vec<Seat> {
        let places = self.places.iter().copied().chain(std::iter::repeat(None));
        people.iter().zip(places).map(|(seat, player)| Seat { player, ..seat.clone() }).collect()
    }
}

/// By number, as far as it has a name.
fn name_of(computer: &Computer) -> String {
    let known = ai::find(computer);
    let about = known.as_ref().map(|a| a.about());
    let name = match about {
        Some(a) if a.original => crate::tr::text("page-ai-original"),
        Some(a) => crate::computers::called(a),
        None => computer.name.clone(),
    };
    let level = about.filter(|a| a.levels.len() > 1).and_then(|a| a.levels.get(usize::from(computer.level).saturating_sub(1)));
    let Some(level) = level else { return name };
    let key = format!("page-ai-level-{}", level.replace(' ', "-"));
    let level = if crate::tr::has(&key) { crate::tr::text(&key) } else { level.clone() };
    format!("{name} ({level})")
}

impl Viewer {
    /// The settlements and who takes them, while that is being chosen.
    pub fn choice(&self) -> Option<&Setup> {
        match &self.room {
            Some(room) => room.setup().filter(|s| s.show.as_ref().is_some_and(|s| s.from.is_some())),
            None => self.choice.alone.as_deref(),
        }
    }

    /// This machine says what becomes of the settlements that nobody takes.
    fn arranges(&self) -> bool {
        self.room.as_ref().is_none_or(Room::is_host)
    }

    fn wish(&mut self, wish: Wish) {
        match (&mut self.room, &mut self.choice.alone) {
            (Some(room), _) => room.wish(wish),
            (None, Some(setup)) => _ = setup.apply(0, wish),
            (None, None) => {}
        }
    }

    fn arrange(&mut self, f: impl FnOnce(&mut Setup)) {
        match (&mut self.room, &mut self.choice.alone) {
            (Some(Room::Host { lobby, .. }), _) => lobby.change(f),
            (None, Some(setup)) => f(setup),
            _ => {}
        }
    }

    /// The settlement of one of the people here.
    fn place(&self, local: usize) -> Option<u8> {
        let own = self.room.as_ref().map_or(0, Room::machine);
        self.choice()?.person(own, local as u8)?.place
    }

    /// Play on from here, or only watch again.
    fn choose(&mut self, on: bool) {
        if self.room.is_some() {
            self.ask(Ask::Take(on));
            return;
        }
        if on {
            self.set_paused(true);
        }
        self.choice = Choice { wanted: on, last: self.choice.last.take(), ..Choice::default() };
    }

    /// Every frame.
    pub(crate) fn tend_choice(&mut self) {
        if let Some(Room::Host { lobby, .. }) = &mut self.room
            && let Some(on) = lobby.show.as_mut().and_then(|s| s.takes.take())
        {
            self.choice.wanted = on;
            if !on {
                lobby.take_nothing();
            }
        }
        if self.choice.wanted && self.is_there() {
            self.choice.wanted = false;
            self.begin_choice();
        }
        self.tend_door();
        let Some(from) = self.choice().and_then(|s| s.show.as_ref()).and_then(|s| s.from) else {
            self.choice.begins = false;
            return;
        };
        if self.tick() == from && self.choice.numbers.as_ref().is_none_or(|n| n.0 != from) {
            self.choice.numbers = Some((from, self.game().samples()));
        }
    }

    fn begin_choice(&mut self) {
        let Way::Film { screen, .. } = &self.way else { return };
        let m = &screen.game;
        match &mut self.room {
            Some(Room::Host { lobby, .. }) => lobby.take_over(m),
            Some(Room::Guest(_)) => return,
            None => {
                let mut names: Vec<String> = self.names.iter().filter(|n| !n.trim().is_empty()).cloned().collect();
                if names.is_empty() {
                    names.push(crate::platform::get().player_name());
                }
                let mut setup = replay::room_for(m, &self.map, &names[0]);
                setup.show = Some(Show { games: m.touched(), ..Show::default() });
                for (local, name) in (0..).zip(names) {
                    setup.apply(HOST, Wish::Join { local, name, device: Device::default() });
                }
                setup.take_over(m, self.choice.last.as_deref());
                self.choice.alone = Some(Box::new(setup));
            }
        }
        // (whoever played then has the same settlement at first)
        let then: Vec<(u8, Option<String>)> = self.header.seats.iter().filter(|s| !s.2 && s.0 > 0).map(|s| (s.0, s.1.clone())).collect();
        let alone = self.room.is_none();
        self.arrange(|s| {
            let free = |s: &Setup, p: u8| s.keeper(p) != Keeper::Lost && s.at(p).next().is_none();
            for i in 0..s.people.len() {
                if s.people[i].place.is_some() {
                    continue;
                }
                let own = then.iter().find(|(p, name)| name.as_ref() == Some(&s.people[i].name) && free(s, *p));
                let own = own.or_else(|| then.iter().find(|(p, _)| alone && free(s, *p))).map(|t| t.0);
                s.people[i].place = own;
            }
        });
    }

    // ---- a door for those who are still to come ----

    /// Alone at first: whoever wants somebody to come needs a room, with a code.
    fn tend_door(&mut self) {
        let opens = self.room.is_none() && self.choice.begins && self.trouble().is_none();
        let Some(setup) = self.choice.alone.as_deref().filter(|s| opens && has_open(s)) else { return };
        let Some(opening) = &self.choice.opening else {
            let (setup, (to, from)) = (setup.clone(), channel());
            std::thread::spawn(move || to.send(online::provider().host_show(setup, online::usual_door())));
            self.choice.opening = Some(from);
            return;
        };
        let opened = match opening.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(anyhow::anyhow!("connecting failed")),
            Ok(opened) => opened,
        };
        self.choice.opening = None;
        match opened {
            Ok(lobby) => self.enter(lobby),
            Err(e) => {
                log::warn!("a room for playing on: {e:#}");
                self.choice.begins = false;
                self.say(format!("{e:#}"));
            }
        }
    }

    /// What was chosen alone goes on in this room.
    fn enter(&mut self, mut lobby: HostLobby<DynLink>) {
        let (Way::Film { screen, clock }, Some(setup)) = (&self.way, self.choice.alone.take()) else { return };
        let m = &screen.game;
        lobby.show(screen.film().clone(), screen.shelf().clone(), m.beat(), m.touched());
        if let Some(show) = &mut lobby.show {
            show.ask(Who { machine: HOST, local: 0 }, Ask::Go(clock.tick()));
        }
        lobby.take_over(m);
        lobby.change(|s| {
            s.places = setup.places;
            for (person, own) in s.people.iter_mut().zip(setup.people) {
                person.place = own.place;
            }
        });
        self.room = Some(Room::Host { lobby: Box::new(lobby), map: None, code: None });
    }

    /// Why it cannot begin as it is chosen now.
    fn trouble(&self) -> Option<String> {
        let setup = self.choice()?;
        let screens = |p: Problem| if let Problem::Screens { machine } = p { Some(machine) } else { None };
        let machine = setup.problems().into_iter().find_map(screens)?;
        let name = setup.machines.iter().find(|m| m.number == machine).map_or("", |m| &m.name);
        Some(tr!("page-problem-screens", name = name))
    }

    /// The people who have not said that they are ready.
    fn unready(&self) -> Vec<&str> {
        let Some(setup) = self.choice() else { return Vec::new() };
        setup.people.iter().filter(|p| !p.ready || p.place.is_none()).map(|p| p.name.as_str()).collect()
    }

    /// While everybody chooses, side by side.
    pub(crate) fn choice_buttons(&self) -> Vec<Control> {
        let seated = (0..self.views.len()).any(|i| self.place(i).is_some()) && self.choice.opening.is_none();
        [seated.then_some(Control::Start), self.may_steer().then_some(Control::Cancel)].into_iter().flatten().collect()
    }

    /// Who can play this settlement from here on, besides the people who choose here: with their names,
    /// and which of them does. Whoever arranges it chooses from them.
    fn keepers(&self, p: u8) -> (Vec<(String, Keeps)>, usize) {
        let Some(setup) = self.choice() else { return (Vec::new(), 0) };
        let now = setup.place(p).and_then(|p| p.computer.as_ref());
        let mut all = setup.computers(p);
        if let Some(c) = now.filter(|c| !all.iter().any(|a| is_same(a, c))) {
            all.insert(0, c.clone());
        }
        let at = match setup.keeper(p) {
            Keeper::Computer => now.and_then(|c| all.iter().position(|a| is_same(a, c))).unwrap_or(0),
            Keeper::Open => all.len(),
            _ => all.len() + 1,
        };
        let computers = all.into_iter().map(|c| (name_of(&c), Keeps::Computer(c)));
        let rest = [(tr!("resume-open"), Keeps::Open), (tr!("resume-idle"), Keeps::Nobody)];
        (computers.chain(rest).collect(), at)
    }

    /// The table of all settlements.
    pub(crate) fn resume(&self) -> Option<Resume> {
        let setup = self.choice()?;
        let own = self.place(self.along.at);
        let most = setup.places.len() as u8;
        let of = |p: u8| {
            let people = matches!(setup.keeper(p), Keeper::People | Keeper::Lost);
            let who = if people || !self.arranges() {
                (vec![self.keeper(p)], 0)
            } else {
                let (all, at) = self.keepers(p);
                (all.into_iter().map(|k| k.0).collect(), at)
            };
            let team = setup.place(p).map(|p| p.team).filter(|_| self.game().has_free_sides());
            let team = team.map(|t| if self.arranges() { ((1..=most).map(|n| n.to_string()).collect(), usize::from(t.saturating_sub(1))) } else { (vec![t.to_string()], 0) });
            let numbers = self.choice.numbers.as_ref().and_then(|n| n.1.get(usize::from(p) - 1));
            let numbers = numbers.map(|s| [Number::Settlers, Number::Soldiers].map(|n| s[n as usize]));
            Place { player: p, color: self.color(p), name: self.settler(p), tribe: self.tribe_of(p), numbers, team, who, own: own == Some(p) }
        };
        let note = match own {
            Some(p) => tr!("again-yours", name = self.settler(p).as_str()),
            None => tr!("again-choose"),
        };
        // (several people here choose one after the other)
        let note = match self.names.get(self.along.at).filter(|_| self.views.len() > 1) {
            Some(name) => format!("{name}: {note}"),
            None => note,
        };
        let seated = self.choice_buttons().contains(&Control::Start);
        Some(Resume {
            title: tr!("again-title", time = replay::clock(self.time().0).as_str()),
            note,
            places: (1..=self.players()).filter(|p| self.game().plays(*p)).map(of).collect(),
            back: self.may_steer().then(|| self.choice_label(Control::Cancel)),
            begin: (self.choice_label(Control::Start), seated),
        })
    }

    pub(crate) fn set_team(&mut self, p: u8, n: usize) {
        self.arrange(|s| {
            let most = s.places.len();
            if let Some(place) = s.place_mut(p).filter(|_| n < most) {
                place.team = n as u8 + 1;
            }
        });
    }

    pub(crate) fn set_keeper(&mut self, p: u8, n: usize) {
        let Some((_, keeps)) = self.keepers(p).0.into_iter().nth(n) else { return };
        self.arrange(|s| match keeps {
            Keeps::Computer(c) => _ = s.set_computer(p, Some(c)),
            Keeps::Open => _ = s.set_keeper(p, Keeper::Open),
            Keeps::Nobody => _ = s.set_keeper(p, Keeper::Nobody),
        });
    }

    pub(crate) fn is_taken(&self, control: Control) -> bool {
        let Some(setup) = self.choice() else { return false };
        match control {
            Control::Seat(p) => setup.keeper(p) != Keeper::Lost && self.place(self.along.at) == Some(p),
            _ => false,
        }
    }

    pub(crate) fn press_choice(&mut self, control: Control) {
        let at = self.along.at;
        match control {
            Control::PlayOn => self.choose(true),
            Control::Cancel => self.choose(false),
            Control::Seat(p) if self.choice().is_none_or(|s| s.keeper(p) == Keeper::Lost) => {}
            // (whoever is alone always plays one of them)
            Control::Seat(p) if self.place(at) == Some(p) && self.room.is_none() && self.views.len() < 2 => {}
            Control::Seat(p) => {
                let place = Some(p).filter(|p| self.place(at) != Some(*p));
                self.wish(Wish::Sit { local: at as u8, place });
            }
            Control::Start => self.ready(),
            _ => {}
        }
    }

    /// The people here are ready, or not any more.
    fn ready(&mut self) {
        let own = self.room.as_ref().map_or(0, Room::machine);
        let Some(setup) = self.choice() else { return };
        let here: Vec<(u8, bool)> = setup.people.iter().filter(|p| p.machine == own && p.place.is_some()).map(|p| (p.local, p.ready)).collect();
        let on = here.iter().any(|p| !p.1);
        // (alone there is nobody to wait for, and a host does not have to wait for those who sleep)
        self.choice.begins = !here.is_empty() && self.arranges() && (!on || self.room.is_none());
        if self.choice.begins {
            return;
        }
        for (local, _) in here {
            self.wish(Wish::Ready { local, on });
        }
    }

    fn recorded_name(&self, p: u8) -> Option<String> {
        self.header.seats.iter().find(|s| s.0 == p).and_then(|s| s.1.clone()).filter(|n| !n.is_empty())
    }

    /// Nobody's name was recorded for it.
    pub(crate) fn is_nameless(&self, p: u8) -> bool {
        self.recorded_name(p).is_none()
    }

    /// The settlement of a player: who had it in the match that was recorded.
    pub(crate) fn settler(&self, p: u8) -> String {
        self.recorded_name(p).unwrap_or_else(|| {
            let text = tr!("net-player", player = u32::from(p));
            let mut letters = text.chars();
            letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect()
        })
    }

    /// The number and colour of a settlement, in the list of all.
    pub(crate) fn plate(&self, control: Control) -> Option<(u8, [u8; 4])> {
        let (Control::Seat(p) | Control::Look(p @ 1..)) = control else { return None };
        Some((p, self.color(p)))
    }

    pub(crate) fn tribe_of(&self, p: u8) -> String {
        crate::tr::text(&format!("page-tribe-{}", wusel_menu::world::tribe_tag(self.game().tribe(p))))
    }

    /// Who has it from now on.
    fn keeper(&self, p: u8) -> String {
        let Some(setup) = self.choice() else { return String::new() };
        match setup.keeper(p) {
            Keeper::People => setup.at(p).map(|p| p.name.as_str()).collect::<Vec<_>>().join(" + "),
            Keeper::Computer => setup.place(p).and_then(|p| p.computer.as_ref()).map_or_else(String::new, name_of),
            Keeper::Open => tr!("resume-open"),
            Keeper::Nobody => tr!("resume-idle"),
            Keeper::Lost => tr!("again-lost"),
        }
    }

    pub(crate) fn choice_label(&self, control: Control) -> String {
        match control {
            Control::Seat(p) => self.settler(p),
            Control::Start if self.room.is_none() => {
                if self.choice().is_some_and(has_open) { tr!("resume-host") } else { tr!("resume-start") }
            }
            Control::Start => {
                let own = self.room.as_ref().map_or(0, Room::machine);
                let ready = self.choice().is_some_and(|s| s.people.iter().filter(|p| p.machine == own && p.place.is_some()).all(|p| p.ready));
                match ready {
                    false => tr!("again-ready"),
                    true if self.arranges() => tr!("again-now"),
                    true => tr!("again-unready"),
                }
            }
            Control::Cancel => tr!("resume-cancel"),
            _ => String::new(),
        }
    }

    /// For the banner: for whom everybody waits.
    pub(crate) fn choice_banner(&self) -> Option<String> {
        self.choice()?;
        if self.choice.opening.is_some() {
            return Some(tr!("mp-connecting"));
        }
        let others = self.unready();
        let waits = self.room.is_some() && !others.is_empty();
        self.trouble().or_else(|| waits.then(|| tr!("again-waits", names = others.join(", ").as_str())))
    }

    /// Whoever watches alone goes back to that. False: there is nothing to close.
    pub(crate) fn step_back(&mut self) -> bool {
        let alone = self.choice().is_some() && self.room.is_none();
        if alone {
            self.choose(false);
        }
        alone
    }

    // ---- into the match ----

    /// Now the match begins, or the host's has: [`go_on`].
    fn goes_on(&self) -> bool {
        match &self.room {
            Some(Room::Guest(g)) => g.game.is_some() && !g.over,
            Some(Room::Host { lobby, .. }) => (lobby.all_ready() || self.choice.begins && self.choice().is_some()) && self.trouble().is_none(),
            None => self.choice.begins && self.trouble().is_none() && self.choice.alone.as_deref().is_some_and(|s| !has_open(s)),
        }
    }

    /// The match as it goes on from here.
    fn moment(&self) -> Result<Match> {
        let Way::Film { screen, .. } = &self.way else { anyhow::bail!("a live game cannot be played on") };
        let mut m = screen.game.clone();
        let setup = self.choice().context("nobody has chosen")?;
        setup.go_on(&mut m, &replay::rulebook(&self.header)?).map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(m)
    }

    /// The match is over, or the people want to try it differently.
    fn come_back(&mut self, room: Option<Room>) {
        self.along.open = room.as_ref().is_some_and(Room::is_host);
        self.room = room;
        (self.choice.alone, self.choice.begins) = (None, false);
        if let Way::Film { clock, .. } = &mut self.way {
            clock.go(self.choice.from);
            clock.paused = true;
        }
        self.jumped = true;
    }
}

fn has_open(setup: &Setup) -> bool {
    (1..=setup.places.len() as u8).any(|p| setup.keeper(p) == Keeper::Open)
}

/// Every frame: whether this session is over because everybody goes from the replay into a match,
/// or from the match back to the replay.
pub fn is_due(session: &Session) -> bool {
    match session {
        Session::Replay(v) => v.goes_on(),
        Session::Guest(g) => g.over,
        _ => false,
    }
}

/// Whether the people here can go back to the replay. (Guests go with their host.)
pub fn can_go_back(session: &Session, behind: Option<&Viewer>) -> bool {
    match session {
        Session::Host(h) => h.room.is_some(),
        Session::Local { .. } => behind.is_some(),
        _ => false,
    }
}

/// What comes after a session that [`is_due`]; also after a match from which the people here want
/// to go back ([`can_go_back`]). `behind`: the replay from which the match goes on, for later.
pub fn next(session: Session, behind: &mut Option<Box<Viewer>>) -> Result<Next> {
    match session {
        Session::Replay(v) => Ok(Next::Go(go_on(v, behind))),
        session => go_back(session, behind),
    }
}

/// Every frame of a match in the window: from a replay into the match, or back with the host. True:
/// something else is shown now.
pub(crate) fn follow(r: &mut Running, el: &ActiveEventLoop) -> bool {
    let session = r.table.as_ref().map(|t| &t.session).or(r.scene.as_ref().map(|s| &s.session));
    let due = session.is_some_and(is_due);
    if due {
        change(r, el);
    }
    due
}

/// The people here want to go back to the replay.
pub(crate) fn back(r: &mut Running, el: &ActiveEventLoop) {
    let session = r.table.as_ref().map(|t| &t.session).or(r.scene.as_ref().map(|s| &s.session));
    if session.is_some_and(|s| can_go_back(s, r.behind.as_deref())) {
        change(r, el);
    }
}

fn change(r: &mut Running, el: &ActiveEventLoop) {
    let next = crate::among::placeholder().and_then(|empty| {
        let session = r.table.as_mut().map(|t| &mut t.session).or(r.scene.as_mut().map(|s| &mut s.session));
        let session = std::mem::replace(session.context("no match")?, empty);
        next(session, &mut r.behind)
    });
    if let Some(sc) = r.scene.as_mut() {
        sc.audio.stop_music();
    }
    let zoom = r.scene.as_ref().map_or(1.0, |s| s.zoom());
    match next {
        Ok(Next::Go(go)) => {
            let (behind, seats) = (r.behind.take(), go.seats(&r.people));
            let goes_on = !go.session.is_replay();
            crate::show_match(r, go.session, go.texture_set, &go.title, seats, zoom);
            r.behind = behind;
            if goes_on {
                hint(r);
            }
        }
        Ok(Next::Wait(room)) => {
            crate::back_to_menu(r, el);
            if let Some(h) = r.home.as_mut() {
                h.wait_for(room);
            }
        }
        Err(e) => {
            log::warn!("{e:#}");
            crate::back_to_menu(r, el);
        }
    }
}

/// Whoever can go back is told how, once at the beginning.
fn hint(r: &mut Running) {
    let text = tr!("again-way-back");
    if let Some(t) = r.table.as_mut().filter(|t| can_go_back(&t.session, r.behind.as_deref())) {
        t.message(&text);
    } else if let Some(sc) = r.scene.as_mut().filter(|s| can_go_back(&s.session, r.behind.as_deref())) {
        sc.ui.push_state(text);
    }
}

fn go_on(mut v: Box<Viewer>, behind: &mut Option<Box<Viewer>>) -> Go {
    let (texture_set, title) = (v.texture_set, v.map.clone());
    v.arrange(Setup::seat_everybody);
    v.choice.from = v.tick();
    let parent = v.id.clone().map(|id| Parent { id, tick: u64::from(v.choice.from) });
    let (session, places) = if let Some(Room::Guest(g)) = v.room.take_if(|r| !r.is_host()) {
        let places = g.players.iter().map(|p| (*p > 0).then_some(*p)).collect();
        (Session::Guest(g), places)
    } else {
        let loading = v.room.as_mut().map(Room::load);
        let game = v.moment();
        if let (Some(room), Some(loading)) = (&mut v.room, loading) {
            room.loaded(loading);
        }
        let game = match game {
            Ok(game) => game,
            Err(e) => {
                log::warn!("playing on: {e:#}");
                v.say(format!("{e:#}"));
                v.choice.begins = false;
                v.choose(false);
                return Go::on(v);
            }
        };
        let places: Vec<Option<u8>> = v.choice().iter().flat_map(|s| &s.people).filter(|p| p.machine == HOST).map(|p| p.place).collect();
        let session = match v.room.take() {
            Some(Room::Host { lobby, code, .. }) => begin(*lobby, code, game, texture_set as u8),
            _ => {
                v.choice.last = v.choice.alone.take();
                Session::again(game, places.first().copied().flatten().unwrap_or(1))
            }
        };
        (session, places)
    };
    replay::set_parent(parent);
    *behind = Some(v);
    Go { session, texture_set, title, places }
}

fn go_back(session: Session, behind: &mut Option<Box<Viewer>>) -> Result<Next> {
    let room = match session {
        Session::Host(h) => {
            let code = h.room_code.clone();
            let lobby = h.back_to_replay().context("this match has no replay behind it")?;
            Some(Room::Host { lobby: Box::new(lobby), map: None, code })
        }
        Session::Guest(mut g) => {
            g.back_to_replay();
            Some(Room::Guest(g))
        }
        _ => None,
    };
    let v = match (behind.take(), room) {
        (Some(mut v), room) => {
            v.come_back(room);
            v
        }
        (None, Some(room)) if room.film().is_some() => Box::new(Viewer::together(room)?),
        (None, Some(room)) => return Ok(Next::Wait(room)),
        (None, None) => anyhow::bail!("this match has no replay behind it"),
    };
    Ok(Next::Go(Go::on(v)))
}
