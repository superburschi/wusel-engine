// SPDX-License-Identifier: GPL-3.0-or-later

//! People who play with others agree on cheats while the match runs: one of them asks, and only if
//! everybody says yes are they allowed. All of it is orders, counted in the same tick on every machine,
//! so replays and savegames know it, too. Whoever comes later or takes over a settlement has agreed on
//! nothing: then the cheats are off until all have said yes again.

use crate::cheats::Trick;
use crate::{Match, Order};
use serde::{Deserialize, Serialize};
use wusel_players::Players;

/// So many seconds everybody has to answer; no answer is a no.
pub const SECONDS: u32 = 30;
/// Whoever was refused can ask again after so many seconds: the question lies over everybody's match.
pub const PAUSE: u32 = 5 * 60;

/// Somebody has asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Vote {
    by: u8,
    /// The last tick that counts.
    until: u32,
}

/// What people have said about it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accord {
    vote: Option<Vote>,
    /// Who has said yes to this one, or to the one that holds.
    yes: Players,
    /// Everybody has: that is why the match allows cheats.
    holds: bool,
    /// Who was refused, and the first tick on which they can ask again.
    refused: Vec<(u8, u32)>,
}

/// How it stands, for the screens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub by: u8,
    pub seconds: u32,
    /// Everybody who has to agree, and whether they have.
    pub people: Vec<(u8, bool)>,
}

impl Accord {
    pub(crate) fn is_empty(&self) -> bool {
        *self == Accord::default()
    }

    /// The question is over, and `by` can ask again from the tick `again` on.
    fn refuse(&mut self, again: u32) {
        let by = self.vote.take().map(|v| v.by);
        self.refused.extend(by.map(|by| (by, again)));
        self.yes = Players::default();
    }
}

impl Match {
    /// Who has a say: everybody who still plays and is no computer player.
    fn voters(&self) -> Vec<u8> {
        (1..=self.players()).filter(|p| self.plays(*p) && self.computer(*p).is_none() && !self.defeated(*p)).collect()
    }

    /// `player` can ask the others now.
    pub fn may_ask_for_cheats(&self, player: u8) -> bool {
        !self.cheats.allowed() && self.accord.vote.is_none() && self.voters().contains(&player) && self.cheats_pause(player).is_none()
    }

    /// `player` was refused and can ask again only after so many seconds.
    pub fn cheats_pause(&self, player: u8) -> Option<u32> {
        let again = self.accord.refused.iter().find(|r| r.0 == player)?.1;
        let left = again.saturating_sub(self.tick());
        (left > 0 && !self.cheats.allowed()).then(|| left.div_ceil(self.beat().per_second()))
    }

    /// Somebody has asked, and not everybody has answered.
    pub fn asked_for_cheats(&self) -> Option<Asked> {
        let v = self.accord.vote.as_ref()?;
        let left = v.until.saturating_sub(self.tick());
        let people = self.voters().into_iter().map(|p| (p, self.accord.yes.contains(p))).collect();
        Some(Asked { by: v.by, seconds: left.div_ceil(self.beat().per_second()), people })
    }

    /// The people have agreed on them while they played.
    pub fn cheats_by_accord(&self) -> bool {
        self.accord.holds
    }

    /// After every tick, before the cheats themselves.
    pub(crate) fn take_votes(&mut self, orders: &[(u8, Order)]) {
        let now = self.tick();
        let again = now + PAUSE * self.beat().per_second();
        self.accord.refused.retain(|r| r.1 > now);
        for (player, order) in orders {
            match order {
                // (whoever has a settlement from now on has not been asked)
                Order::Computer { player: p, computer: None } if *player == 0 => _ = self.accord.yes.remove(*p),
                Order::Cheat(Trick::Ask) if self.may_ask_for_cheats(*player) => {
                    let until = self.tick() + SECONDS * self.beat().per_second();
                    let refused = std::mem::take(&mut self.accord.refused);
                    self.accord = Accord { vote: Some(Vote { by: *player, until }), refused, ..Accord::default() };
                    self.accord.yes.insert(*player);
                }
                Order::Cheat(Trick::Agree(true)) if self.accord.vote.is_some() && self.voters().contains(player) => _ = self.accord.yes.insert(*player),
                Order::Cheat(Trick::Agree(false)) if self.accord.vote.is_some() && self.voters().contains(player) => self.accord.refuse(again),
                _ => {}
            }
        }
        if self.accord.is_empty() {
            return;
        }
        let all = self.voters().iter().all(|p| self.accord.yes.contains(*p));
        match &self.accord.vote {
            Some(_) if all => {
                (self.accord.vote, self.accord.holds) = (None, true);
                self.agree_on_cheats(true);
            }
            Some(v) if now >= v.until => self.accord.refuse(again),
            None if self.accord.holds && !all => {
                self.accord = Accord::default();
                self.agree_on_cheats(false);
                // (what somebody has switched on is off when they agree again)
                self.forget_cheats();
            }
            _ => {}
        }
    }
}
