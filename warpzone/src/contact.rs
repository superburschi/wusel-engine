// SPDX-License-Identifier: GPL-3.0-or-later

//! When there is contact with Warpzone at all. One program is for everybody, and most people never
//! play over the internet: until somebody has said on the page for that that they want to, there is
//! no key, no account and no request, and nothing in here is even asked ([`opened`]). Afterwards it
//! is as with every game of Warpzone, as long as the option `online_service` is on ([`allowed`]).
//!
//! Started by Warpzone's launcher, or installed by it ([`by_launcher`]), there is nobody to ask:
//! whoever has the launcher plays there already. It brings the updates of what it has installed
//! ([`kept_by_launcher`]).

use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

/// The launcher sets it for whatever it starts.
#[cfg(not(target_os = "android"))]
const LAUNCHED: &str = "WARPZONE_LAUNCHED";
/// It lies in the folder of every version the launcher has installed.
const MANAGED: &str = ".warpzone-managed";
/// The launcher's app. One of another server has a name of its own ([`is_a_launcher`]).
#[cfg(target_os = "android")]
const LAUNCHER: &str = "gg.warpzone.launcher";

/// The launcher had an app of ours for itself once. It gets no more updates, but it is still here,
/// with savegames that only it can read.
#[cfg(target_os = "android")]
pub fn has_old_app() -> bool {
    wusel_engine::android::has_app("gg.warpzone.wusel_engine")
}

/// The current intent is the launcher's. (Any app may write one: without the launcher it is not.)
#[cfg(target_os = "android")]
pub fn sent_by_launcher() -> bool {
    wusel_engine::android::launched() && is_a_launcher("")
}

/// Every launcher takes the action with which a game hands over to another one. `app` empty: is
/// there one at all?
#[cfg(target_os = "android")]
fn is_a_launcher(app: &str) -> bool {
    let known = if app.is_empty() { wusel_engine::android::has_app(LAUNCHER) } else { app == LAUNCHER };
    known || wusel_engine::android::takes_action(warpzone_kit::warp::android::WARP_ACTION, app)
}

/// A launcher has installed this app, and so brings its updates. It passes over a copy that came
/// from elsewhere, even if it starts it: that one looks for its updates itself.
#[cfg(target_os = "android")]
pub fn kept_by_launcher() -> bool {
    static KEPT: OnceLock<bool> = OnceLock::new();
    *KEPT.get_or_init(|| {
        let by = wusel_engine::android::installer();
        !by.is_empty() && is_a_launcher(&by)
    })
}

/// The launcher brings the updates of this copy.
#[cfg(not(target_os = "android"))]
pub fn kept_by_launcher() -> bool {
    by_launcher()
}

/// Warpzone's launcher has started this program or looks after it. That holds for the whole run.
pub fn by_launcher() -> bool {
    static BY: OnceLock<bool> = OnceLock::new();
    *BY.get_or_init(|| {
        #[cfg(target_os = "android")]
        let by = kept_by_launcher() || sent_by_launcher();
        #[cfg(not(target_os = "android"))]
        let by = is_launched(std::env::var(LAUNCHED).ok().as_deref(), wusel_formats::home::program_folder().as_deref());
        by
    })
}

#[cfg_attr(target_os = "android", allow(dead_code))]
fn is_launched(said: Option<&str>, program: Option<&Path>) -> bool {
    // (the program is in a folder of the version's, on a Mac deep in a bundle)
    said == Some("1") || program.is_some_and(|p| p.ancestors().take(6).any(|f| f.join(MANAGED).is_file()))
}

/// In this run; what is kept says it for the next ones (`accounts::has_played`).
static OPENED: AtomicBool = AtomicBool::new(false);

/// Somebody here plays over Warpzone, or has the launcher. Asks files only, and no settings: those
/// are read from a folder that depends on this.
pub fn opened() -> bool {
    if by_launcher() || OPENED.load(Ordering::Relaxed) {
        return true;
    }
    // (a start as on the first day knows nobody)
    let kept = !wusel_engine::fresh::is_clean() && crate::accounts::has_played();
    if kept {
        OPENED.store(true, Ordering::Relaxed);
    }
    kept
}

/// 0: not known yet, 1: no, 2: yes.
static ALLOWED: AtomicU8 = AtomicU8::new(0);

/// Somebody uses the code of an account they have elsewhere ([`with_a_code`]).
static CODE: AtomicBool = AtomicBool::new(false);

/// There may be contact now. Not for what the settings themselves ask on their way.
pub fn allowed() -> bool {
    let yes = opened() && wusel_engine::settings::get().online_service;
    ALLOWED.store(1 + yes as u8, Ordering::Relaxed);
    // (whatever is forgotten elsewhere ends here, before it leaves the machine)
    warpzone_core::set_offline(!yes && !CODE.load(Ordering::Relaxed));
    yes
}

/// The same for a crash: nothing is waited for, and nothing is read. A crash before anybody knows
/// goes the public way.
pub fn allowed_in_a_crash() -> bool {
    match ALLOWED.load(Ordering::Relaxed) {
        0 => by_launcher(),
        n => n == 2,
    }
}

/// Before anything else runs: nothing leaves this machine until somebody has looked ([`allowed`]).
pub fn begin() {
    warpzone_core::set_offline(!by_launcher());
}

/// Somebody has said yes. `name`: what they want to be called there, if they have no name yet.
pub fn open(name: &str) -> anyhow::Result<()> {
    crate::accounts::begin(name)?;
    OPENED.store(true, Ordering::Relaxed);
    allowed();
    Ok(())
}

/// With the code of an account that they have on another device somebody says yes as well, but only
/// once it was right is Warpzone opened here: `link` asks for nothing else.
pub fn with_a_code<T>(link: impl FnOnce() -> anyhow::Result<T>) -> anyhow::Result<T> {
    CODE.store(true, Ordering::Relaxed);
    warpzone_core::set_offline(false);
    let done = link();
    CODE.store(false, Ordering::Relaxed);
    if done.is_ok() {
        OPENED.store(true, Ordering::Relaxed);
    }
    allowed();
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_has_started_us() {
        let tmp = std::env::temp_dir().join(format!("wusel-contact-{}", std::process::id()));
        let (theirs, ours) = (tmp.join("4.0.1/wusel-engine"), tmp.join("own/Wusel Engine"));
        std::fs::create_dir_all(&theirs).unwrap();
        std::fs::create_dir_all(&ours).unwrap();
        std::fs::write(tmp.join("4.0.1").join(MANAGED), "").unwrap();
        assert!(is_launched(None, Some(&theirs)), "installed by the launcher, started from anywhere");
        assert!(!is_launched(None, Some(&ours)) && !is_launched(Some("0"), None));
        assert!(is_launched(Some("1"), Some(&ours)), "somebody's own copy, started by the launcher");
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}
