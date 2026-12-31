// SPDX-License-Identifier: GPL-3.0-or-later

//! The cheats of Settlers IV at this screen: their keys, and what is to be seen of them. What
//! they do is the match's ([`wusel_match::cheats`]).

use crate::scene::Scene;
use crate::scene::hand::Mods;
use crate::session::Session;
use winit::keyboard::KeyCode;
use wusel_match::cheats::Trick;
use wusel_match::{GameId, Order};

/// What the screen knows of them.
#[derive(Default)]
pub struct Seen {
    pub sight: bool,
    /// They go on as this player as soon as they can cheat there, too.
    next: Option<u8>,
    /// The match stands still by a key of the cheats: another of them lets it go on.
    stands: bool,
}

const NUMBERS: [KeyCode; 10] = [
    KeyCode::Numpad0,
    KeyCode::Numpad1,
    KeyCode::Numpad2,
    KeyCode::Numpad3,
    KeyCode::Numpad4,
    KeyCode::Numpad5,
    KeyCode::Numpad6,
    KeyCode::Numpad7,
    KeyCode::Numpad8,
    KeyCode::Numpad9,
];

/// So many milliseconds a tick lasts at the speeds 1 to 9 of the original. (They are no whole
/// multiples of the usual speed: 2 is 1.5 times as fast, 9 more than 23 times.)
const TICKS: [u32; 9] = [71, 47, 35, 23, 17, 14, 11, 10, 3];

/// What a key does while the cheats are on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    Sight,
    PlayAs(u8),
    /// One of the original's speeds, from 1.
    Speed(u8),
    Stand,
    /// A single tick, then it stands still.
    Tick,
}

/// How many times as fast as usual that is.
fn times(speed: u8) -> f32 {
    TICKS[0] as f32 / TICKS[usize::from(speed.clamp(1, 9)) - 1] as f32
}

/// `alone`: nobody else plays along at another machine.
fn does(code: KeyCode, mods: Mods, alone: bool) -> Option<Does> {
    let ctrl = mods == Mods::new(false, true, false);
    let plain = mods == Mods::new(false, false, false);
    let number = NUMBERS.iter().position(|k| *k == code).map(|i| i as u8);
    match (code, number) {
        (KeyCode::F8, _) if ctrl => Some(Does::Sight),
        (_, Some(player)) if ctrl && alone && player > 0 => Some(Does::PlayAs(player)),
        (_, Some(0)) if plain && alone => Some(Does::Stand),
        (_, Some(n)) if plain && alone => Some(Does::Speed(n)),
        (KeyCode::NumpadDecimal | KeyCode::NumpadComma, _) if plain && alone => Some(Does::Tick),
        _ => None,
    }
}

/// Whether the cheats have this key while they are on, so that nothing else hears of it.
#[cfg(test)]
pub(crate) fn takes(code: KeyCode, mods: Mods) -> bool {
    does(code, mods, true).is_some()
}

impl Scene {
    pub fn cheats_on(&self) -> bool {
        !self.session.is_replay() && self.session.running().cheats().on(self.own_player())
    }

    /// For achievements: a match that is played from its beginning, without cheats and without a script
    /// that could give anything to anybody.
    pub fn counts(&self) -> bool {
        let m = self.session.running();
        let counts = !self.session.is_replay() && !self.session.is_back() && !self.session.is_again();
        counts && self.looked.is_none() && !m.cheats().used() && m.scripts().is_none()
    }

    /// The keys that the original has while its cheats are on. True: it was one.
    pub fn cheat_key(&mut self, code: KeyCode, mods: Mods, repeat: bool) -> bool {
        if repeat || !self.cheats_on() {
            return false;
        }
        let alone = matches!(self.session, Session::Local { .. });
        // (also while they look at another one)
        let own = self.own_player();
        match does(code, mods, alone) {
            Some(Does::Sight) => {
                let sight = !self.session.running().cheats().sees_all(own);
                self.session.command(own, Order::Cheat(Trick::Sight(sight)));
            }
            Some(Does::PlayAs(player)) => self.play_as(player),
            Some(Does::Speed(speed)) => {
                self.speed = times(speed);
                if std::mem::take(&mut self.flow.cheats.stands) {
                    self.net.local_paused = false;
                }
            }
            Some(Does::Stand) => self.stand_still(),
            Some(Does::Tick) => {
                self.stand_still();
                let (tick, stands) = (self.session.running().beat().length(), self.flow.cheats.stands);
                (self.net.local_paused, self.speed) = (false, 1.0);
                self.advance(tick);
                (self.net.local_paused, self.flow.cheats.stands) = (true, stands);
            }
            None => return false,
        }
        true
    }

    /// (Whoever has paused it with the usual key goes on with that one.)
    fn stand_still(&mut self) {
        self.ahead = None;
        self.flow.cheats.stands |= !std::mem::replace(&mut self.net.local_paused, true);
    }

    /// Whoever plays alone goes on as this player, with the cheats on.
    pub fn play_as(&mut self, player: u8) {
        let m = self.session.running();
        let alone = matches!(self.session, Session::Local { .. });
        if alone && player != self.own_player() && m.plays(player) && m.game_of(player) == GameId::S4 {
            self.flow.cheats.next = Some(player);
            self.session.command(player, Order::Cheat(Trick::Switch(true)));
        }
    }

    /// Shows what the last ticks have changed.
    pub(crate) fn follow_cheats(&mut self) {
        let m = self.session.running();
        if let Some(player) = self.flow.cheats.next.filter(|p| m.cheats().on(*p)) {
            self.flow.cheats.next = None;
            self.session.play_as(player);
            self.set_view(player);
            self.clear_selection();
            self.flow.cheats.sight = false;
        }
        self.flow.cheats.stands &= self.net.local_paused;
        let cheats = self.session.running().cheats();
        let own = self.own_player();
        let (on, sight) = (cheats.on(own), self.session.sees_all(own));
        // (a sign at the top says so as long as it lasts)
        self.ui.script.cheats = on;
        if sight != self.flow.cheats.sight
            && let Some(fog) = &mut self.mil.fog
        {
            fog.set_reveal(sight);
            // (at once, also while the match stands still: one round until it begins, and two more)
            (0..3 * 40).for_each(|_| fog.update(self.session.game()));
            self.flow.cheats.sight = sight;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_block() {
        let [plain, ctrl] = [false, true].map(|ctrl| Mods::new(false, ctrl, false));
        let of = |code, mods| does(code, mods, true);
        assert_eq!(of(KeyCode::Numpad0, plain), Some(Does::Stand));
        assert_eq!(of(KeyCode::Numpad1, plain), Some(Does::Speed(1)));
        assert_eq!(of(KeyCode::Numpad9, plain), Some(Does::Speed(9)));
        assert_eq!(of(KeyCode::NumpadDecimal, plain), Some(Does::Tick));
        assert_eq!((of(KeyCode::Numpad0, ctrl), of(KeyCode::Numpad4, ctrl)), (None, Some(Does::PlayAs(4))));
        // over a network nobody alone decides how fast it goes
        assert!(NUMBERS.into_iter().chain([KeyCode::NumpadDecimal]).all(|k| does(k, plain, false).is_none()));
    }

    /// As long as a tick of the original takes, and no whole multiples.
    #[test]
    fn speeds_of_the_original() {
        assert_eq!(times(1), 1.0);
        let said: Vec<String> = (1..=9).map(|n| crate::pace::said(times(n), None)).collect();
        assert_eq!(said, ["1×", "1.5×", "2×", "3.1×", "4.2×", "5.1×", "6.5×", "7.1×", "23.7×"]);
    }
}
