// SPDX-License-Identifier: GPL-3.0-or-later

//! The device to hear the games with, chosen in the settings: the first choice follows the system,
//! then come those that are connected. One that somebody has chosen stays chosen, and in the list,
//! while it is unplugged; until it is back the system's own one is heard.

use crate::settings::{self, Settings};
use wusel_sound::device::{self, Output};

/// The option is there where a program can choose: Linux desktops let people do that for every
/// program in their own mixer, and remember it.
pub fn offered() -> bool {
    cfg!(any(windows, target_os = "macos")) && (!device::outputs().is_empty() || settings::get().sound_output.is_some())
}

/// Those that are connected, and the chosen one.
fn listed(chosen: Option<&Output>) -> Vec<Output> {
    let mut all = device::outputs();
    all.extend(chosen.filter(|c| all.iter().all(|o| o.id != c.id)).cloned());
    all
}

/// The number of the chosen one in the list, from 1 on; 0: as the system says.
pub fn value(s: &Settings) -> i32 {
    let chosen = s.sound_output.as_ref();
    chosen.and_then(|c| listed(Some(c)).iter().position(|o| o.id == c.id)).map_or(0, |n| n as i32 + 1)
}

pub fn choose(v: i32, s: &mut Settings) {
    let n = usize::try_from(v).ok().and_then(|v| v.checked_sub(1));
    s.sound_output = n.and_then(|n| listed(s.sound_output.as_ref()).into_iter().nth(n));
    device::choose(s.sound_output.as_ref().map(|o| o.id.clone()));
}

/// What the choices are called.
pub fn names() -> Vec<String> {
    let there = device::outputs();
    let name = |o: Output| if there.iter().any(|t| t.id == o.id) { o.name } else { tr!("opt-sound-output-away", name = o.name.as_str()) };
    std::iter::once(tr!("opt-sound-output-system")).chain(listed(settings::get().sound_output.as_ref()).into_iter().map(name)).collect()
}
