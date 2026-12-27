// SPDX-License-Identifier: GPL-3.0-or-later

//! The option `strongest_in`: the sign for a full tower brings in the strongest soldiers near by
//! and sends weaker ones out for them ([`wusel_game::strongest`]). Everything becomes ordinary
//! orders, so the others in a network match notice nothing of it.

use wusel_game::entity::Id;
use wusel_game::game::Command;
use wusel_game::strongest::Filling;

use super::Scene;

impl Scene {
    /// The sign was pressed for this tower. Says whether the strongest ones are fetched.
    pub(super) fn fetch_strongest(&mut self, id: Id) -> bool {
        if !crate::options::on("strongest_in") || self.looked.is_some() || self.session.is_replay() || !self.is_own_building(id) {
            return false;
        }
        if self.hand.fillings.iter().any(|f| f.tower == id) {
            return true;
        }
        let Some(filling) = Filling::new(self.session.game(), id) else { return false };
        self.hand.fillings.push(filling);
        true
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
