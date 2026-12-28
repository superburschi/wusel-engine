// SPDX-License-Identifier: GPL-3.0-or-later

//! The platform's service for matches over the internet is spoken with only after somebody has
//! said yes: whatever needs it waits here for that. While it is switched off, nothing gets through.

use super::{Home, gather};
use crate::online::{HostVis, Online as _, Target};
use crate::{lan::Lan, platform, savegame, settings};
use std::path::Path;
use wusel_menu::Out;
use wusel_menu::world::{Online, Service};

impl Home {
    /// `true`: this has to wait, people are asked first (it follows when they agree), or it cannot
    /// be done at all, and they know why.
    pub(super) fn asks_first(&mut self, out: &Out) -> bool {
        let Some(s) = platform::get().online() else { return false };
        let on = settings::get().online_service;
        if on && s.opened() {
            return false;
        }
        let its = |t: Target| !Lan.knows(&t) && s.knows(&t);
        let needed = match out {
            Out::Door(d) | Out::ShowReplay { door: d, .. } => gather::vis(*d) != HostVis::Local,
            Out::Seek(Some(_)) => true,
            Out::Join(id) | Out::Watch(id) => its(Target::Room { id: id.clone(), secret: None }),
            Out::JoinCode(code) => its(Target::Code(code.clone())),
            // (while it is off, those from there go on in the local network)
            Out::Load(id) | Out::HostSave(id) if on && savegame::is_network(Path::new(id)) => {
                savegame::network_host(Path::new(id)).ok().flatten().is_some_and(|h| s.knows_player(&h))
            }
            _ => false,
        };
        if needed && on {
            self.menu.world.online.service = gather::service();
            self.menu.ask_online(&mut self.ui, vec![out.clone()]);
        } else if needed {
            self.error(&tr!("online-is-off"));
        }
        needed
    }

    /// Somebody has said yes, and what they want to be called there.
    pub(super) fn go_online(&mut self, name: &str) {
        let folder = platform::get().save_dir();
        let opened = platform::get().online().map_or(Ok(()), |s| s.open(name));
        if platform::get().save_dir() == folder {
            // (nearly always: what is theirs stays, only the name may be another. Everything read
            // anew would keep them waiting right after the first yes)
            if let Some(p) = self.menu.world.people.iter_mut().find(|p| p.seat == 0) {
                p.name = platform::own_name();
            }
            self.saves_changed();
        } else {
            settings::reload();
            self.other_player();
        }
        self.service_changed();
        if let Err(e) = opened {
            self.error(&format!("{e:#}"));
        }
    }

    /// The service has not let somebody in with the name they wanted: they choose another. `false`:
    /// it is something else.
    pub(super) fn asks_name_again(&mut self) -> bool {
        if self.menu.world.online.service != Service::On || !matches!(gather::service(), Service::New { .. }) {
            return false;
        }
        self.service_changed();
        self.menu.ask_online(&mut self.ui, Vec::new());
        true
    }

    /// The service is there now, or not any more.
    pub(super) fn service_changed(&mut self) {
        let service = gather::service();
        if service != Service::On && self.menu.world.lobby.code.is_some() {
            self.close_room();
        }
        let w = &mut self.menu.world;
        w.can = gather::can();
        w.online = Online { service, account: gather::account(), ..Online::default() };
        self.options_changed();
        if self.browser.is_some() {
            self.serve(Out::Look(true));
        }
        self.menu.refresh(&mut self.ui);
    }
}
