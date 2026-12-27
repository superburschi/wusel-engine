// SPDX-License-Identifier: GPL-3.0-or-later

//! The option `strongest_in`: the sign for a full tower brings in the strongest soldiers near by
//! and sends weaker ones out for them ([`wusel_game::strongest`]). Everything becomes ordinary
//! orders, so the others in a network match notice nothing of it.

use wusel_game::entity::Id;
use wusel_game::game::{Command, Game};
use wusel_game::strongest::Filling;

use super::Scene;

/// Says whether the strongest ones are fetched for this tower; if not, the order goes out as it is.
fn begin(on: bool, g: &Game, fillings: &mut Vec<Filling>, id: Id) -> bool {
    if !on || fillings.iter().any(|f| f.tower == id) {
        return on;
    }
    let filling = Filling::new(g, id);
    let begun = filling.is_some();
    fillings.extend(filling);
    begun
}

impl Scene {
    /// The sign was pressed for this tower. Says whether the strongest ones are fetched.
    pub(super) fn fetch_strongest(&mut self, id: Id) -> bool {
        let on = crate::options::on("strongest_in");
        if self.looked.is_some() || self.session.is_replay() || !self.is_own_building(id) {
            return false;
        }
        begin(on, self.session.game(), &mut self.hand.fillings, id)
    }

    /// Any other order for the soldiers of a tower ends it.
    pub(super) fn end_filling(&mut self, c: &Command) {
        if let Command::TowerCommand { id, .. } = c {
            self.hand.fillings.retain(|f| f.tower != *id);
        }
    }

    /// Once per picture.
    pub(super) fn fill_towers(&mut self) {
        if self.hand.fillings.is_empty() || self.looked.is_some() {
            return;
        }
        let (mut fillings, mut orders, mut on) = (std::mem::take(&mut self.hand.fillings), Vec::new(), Vec::new());
        for i in 0..fillings.len() {
            let others = fillings.iter().enumerate().filter(|(n, _)| *n != i);
            let taken: Vec<Id> = others.flat_map(|(_, f)| f.called()).copied().collect();
            on.push(fillings[i].go_on(self.session.game(), &taken, &mut orders));
        }
        let mut on = on.into_iter();
        fillings.retain(|_| on.next() == Some(true));
        for c in orders {
            self.send_order(c);
        }
        self.hand.fillings = fillings;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wusel_game::military::{TowerOp, bt};

    /// The state after the sign was pressed and 1500 ticks went by (with the installed game only).
    fn pressed(on: bool, through: bool) -> Option<(u64, usize)> {
        let (mut g, ids) = crate::scene::many::tests::with(&[(bt::SMALL_TOWER, true)])?;
        for _ in 0..500 {
            g.step(&[]);
        }
        let (mut fillings, fill) = (Vec::new(), Command::TowerCommand { id: ids[0], op: TowerOp::Fill });
        let begun = through && begin(on, &g, &mut fillings, ids[0]);
        assert_eq!(begun, through && on);
        g.step(&if begun { vec![] } else { vec![(1, fill)] });
        let mut given = 0;
        for _ in 0..1500 {
            let mut orders = Vec::new();
            fillings.retain_mut(|f| f.go_on(&g, &[], &mut orders));
            given += orders.len();
            g.step(&orders.into_iter().map(|c| (1, c)).collect::<Vec<_>>());
        }
        Some((g.state_hash(), given))
    }

    #[test]
    fn without_the_option_the_sign_is_as_before() {
        let (Some(before), Some(off), Some(on)) = (pressed(false, false), pressed(false, true), pressed(true, true)) else { return };
        assert_eq!(off, before);
        assert!(on.1 > 0, "with it, orders of its own go out");
    }
}
