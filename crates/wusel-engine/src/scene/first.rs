//! Keys for the building sites that come first: all of one kind together, and none any more. There is
//! no order for that: each site gets the one that turns it round, and only if it is not yet as it
//! shall be.

use super::Scene;
use wusel_game::entity::{Id, Kind};
use wusel_game::game::{Command, Game};
use wusel_game::ids::building;
use std::collections::HashMap;

/// So many ticks an order may be on its way (over a network at most `MAX_DELAY`, 28). After that it was
/// refused: the site is as it is.
const ON_ITS_WAY: u32 = 50;
/// So many sites of an area may come first in the original (`Game::toggle_site_priority`).
const MOST: usize = 10;

/// What was ordered and may not have happened yet, by the unique numbers of the sites: whoever presses a
/// key twice does not turn round what is only on its way.
#[derive(Default)]
pub struct Sent(HashMap<u32, (bool, u32)>);

impl Sent {
    /// Whether this site comes first, as soon as all orders have arrived.
    fn is_first(&self, g: &Game, id: Id) -> bool {
        let uid = g.entities.get(id).map_or(0, |e| e.uid);
        let sent = self.0.get(&uid).filter(|s| g.tick < s.1 + ON_ITS_WAY).map(|s| s.0);
        sent.unwrap_or_else(|| g.entities.building(id).is_some_and(|b| b.priority))
    }

    /// The order that turns it round goes out.
    pub(super) fn note(&mut self, g: &Game, id: Id) {
        let first = !self.is_first(g, id);
        self.0.retain(|_, s| g.tick < s.1 + ON_ITS_WAY);
        if let Some(e) = g.entities.get(id) {
            self.0.insert(e.uid, (first, g.tick));
        }
    }

    /// Those that are turned round so that all sites like this one are the other way than it is now, itself
    /// and the oldest before the rest; whether they come first then, how many of them do, and how many
    /// there are. An area has room for only so many.
    fn like(&self, g: &Game, player: u8, id: Id) -> Option<Turned> {
        let btype = building::plain(g.entities.building(id).filter(|b| b.site.is_some())?.btype);
        let mut all = sites(g, player);
        all.retain(|s| g.entities.building(*s).is_some_and(|b| building::plain(b.btype) == btype));
        all.sort_by_key(|s| *s != id);
        let first = !self.is_first(g, id);
        let mut turned: Vec<Id> = all.iter().copied().filter(|s| self.is_first(g, *s) != first).collect();
        if first {
            let most = match g.tweaks.settler_limit {
                more @ 0..=2 => MOST << more,
                _ => usize::MAX,
            };
            let mut there: HashMap<u32, usize> = HashMap::new();
            for s in sites(g, player).into_iter().filter(|s| self.is_first(g, *s)) {
                *there.entry(g.entity_eco(s)).or_default() += 1;
            }
            turned.retain(|s| {
                let n = there.entry(g.entity_eco(*s)).or_default();
                *n += 1;
                *n <= most
            });
        }
        let before = all.iter().filter(|s| self.is_first(g, **s)).count();
        let now = if first { before + turned.len() } else { 0 };
        Some(Turned { sites: turned, first, now, all: all.len() })
    }
}

#[derive(Debug, PartialEq)]
struct Turned {
    sites: Vec<Id>,
    first: bool,
    now: usize,
    all: usize,
}

/// The building sites of a player, the oldest first.
fn sites(g: &Game, player: u8) -> Vec<Id> {
    let own = g.entities.iter().filter(|e| e.alive && e.owner == player);
    let own = own.filter(|e| matches!(&e.kind, Kind::Building(b) if b.site.is_some()));
    let mut all: Vec<(u32, Id)> = own.map(|e| (e.uid, e.id)).collect();
    all.sort_unstable();
    all.into_iter().map(|s| s.1).collect()
}

impl Scene {
    /// Whoever watches a replay or looks at another player orders nothing, so nothing is told either.
    fn orders_sites(&self) -> bool {
        self.looked.is_none() && !self.session.is_replay()
    }

    /// All building sites like the one whose page is open come first, or none of them any more. False:
    /// no such page is open.
    pub(super) fn first_of_kind(&mut self) -> bool {
        let Some(id) = self.ui.building_shown().filter(|id| self.orders_sites() && self.is_own_building(*id)) else { return false };
        let g = self.session.game();
        let Some(t) = self.hand.first.like(g, self.player, id) else { return false };
        let btype = g.entities.building(id).map_or(0, |b| b.btype);
        let names = &self.ui.building_names;
        let name = names.get(&btype).or_else(|| names.get(&building::canonical(btype))).cloned().unwrap_or_default();
        for id in t.sites {
            self.player_command(Command::SitePriority { id });
        }
        self.ui.push_state(match (t.first, t.now < t.all) {
            (true, true) => tr!("sites-first-some", count = t.now, all = t.all, name = name.as_str()),
            (true, false) => tr!("sites-first", count = t.all, name = name.as_str()),
            (false, _) => tr!("sites-not-first", count = t.all, name = name.as_str()),
        });
        true
    }

    /// No building site comes before the others any more.
    pub(super) fn none_first(&mut self) -> bool {
        if !self.orders_sites() {
            return false;
        }
        let g = self.session.game();
        let all: Vec<Id> = sites(g, self.player).into_iter().filter(|s| self.hand.first.is_first(g, *s)).collect();
        let told = if all.is_empty() { tr!("sites-none-first-before") } else { tr!("sites-none-first") };
        for id in all {
            self.player_command(Command::SitePriority { id });
        }
        self.ui.push_state(told);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::many::tests::with;
    use super::*;

    fn turn(g: &mut Game, sent: &mut Sent, ids: &[Id]) {
        ids.iter().for_each(|id| sent.note(g, *id));
        let all: Vec<_> = ids.iter().map(|id| (1, Command::SitePriority { id: *id })).collect();
        g.step(&all);
    }

    #[test]
    fn all_of_a_kind_are_alike() {
        let (hut, store) = (building::WOODCUTTERHUT, building::STORAGEAREA);
        let Some((mut g, ids)) = with(&[(hut, false), (hut, false), (store, false), (hut, false), (hut, true)]) else { return };
        let [a, b, other, c, built] = ids[..] else { unreachable!() };
        let mut sent = Sent::default();
        assert_eq!(sent.like(&g, 1, built), None, "it is no site");
        turn(&mut g, &mut sent, &[b]);
        // the one that has it already keeps it, and the one that is chosen says which way
        let t = sent.like(&g, 1, a).unwrap();
        assert_eq!(t, Turned { sites: vec![a, c], first: true, now: 3, all: 3 });
        assert_eq!(sent.like(&g, 1, b).unwrap(), Turned { sites: vec![b], first: false, now: 0, all: 3 });
        turn(&mut g, &mut sent, &t.sites);
        assert!([a, b, c].iter().all(|id| g.entities.building(*id).unwrap().priority) && !g.entities.building(other).unwrap().priority);
        assert_eq!(sent.like(&g, 1, a).unwrap().sites, [a, b, c]);
    }

    /// Two presses, and the first order has not arrived: it is not turned round twice.
    #[test]
    fn what_is_on_its_way_counts() {
        let hut = building::WOODCUTTERHUT;
        let Some((mut g, ids)) = with(&[(hut, false), (hut, false)]) else { return };
        let mut sent = Sent::default();
        ids.iter().for_each(|id| sent.note(&g, *id));
        assert!(ids.iter().all(|id| sent.is_first(&g, *id)));
        assert_eq!(sent.like(&g, 1, ids[0]).unwrap(), Turned { sites: ids.clone(), first: false, now: 0, all: 2 });
        // an order that was refused is forgotten
        for _ in 0..=ON_ITS_WAY {
            g.step(&[]);
        }
        assert!(!ids.iter().any(|id| sent.is_first(&g, *id)));
    }

    /// As many as the match lets come first, so that what is told is true.
    #[test]
    fn an_area_has_room_for_ten() {
        let Some((mut g, ids)) = with(&[(building::WOODCUTTERHUT, false); 12]) else { return };
        let mut sent = Sent::default();
        let last = ids[11];
        let t = sent.like(&g, 1, last).unwrap();
        assert_eq!((t.sites.len(), t.sites[0], t.now, t.all), (10, last, 10, 12));
        turn(&mut g, &mut sent, &t.sites);
        let first = |g: &Game| ids.iter().filter(|id| g.entities.building(**id).unwrap().priority).count();
        assert_eq!(first(&g), 10);
        g.tweaks.settler_limit = 1;
        let t = sent.like(&g, 1, *ids.iter().find(|id| !sent.is_first(&g, **id)).unwrap()).unwrap();
        assert_eq!((t.sites.len(), t.now), (2, 12));
        turn(&mut g, &mut sent, &t.sites);
        assert_eq!(first(&g), 12);
    }
}
