// SPDX-License-Identifier: GPL-3.0-or-later

//! What other programs do for us: the browser, the file manager, the
//! clipboard.

use std::path::{Path, PathBuf};
use wusel_match::{GameId, copies, lends};

/// Open a page in the browser. Many of the links come from lists other people
/// make: nothing but pages of the web.
pub fn web(url: &str) -> bool {
    let page = url.starts_with("https://") || url.starts_with("http://");
    if !page || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        log::warn!("not a web page: {url:?}");
        return false;
    }
    #[cfg(target_os = "android")]
    return crate::android::open_web(url);
    #[cfg(not(target_os = "android"))]
    open(url.as_ref())
}

/// Show a folder in the file manager.
pub fn folder(path: &Path) -> bool {
    path.is_dir() && !cfg!(target_os = "android") && open(path.as_ref())
}

/// Open the manual that came with the game.
pub fn manual(game: GameId) -> bool {
    the_manual(game).is_some_and(|p| open(p.as_ref()))
}

/// Whether there is one that can be opened here.
pub fn has_manual(game: GameId) -> bool {
    the_manual(game).is_some()
}

fn the_manual(game: GameId) -> Option<PathBuf> {
    if cfg!(target_os = "android") { None } else { manual_among(game, lends::with_manuals(game), &crate::tr::language()) }
}

/// The one of the first copy that has it in the player's language, else the first of all. The pages of III are in one
/// language each, its PDF is in English; the other games have theirs in all of them.
fn manual_among(game: GameId, copies: Vec<PathBuf>, language: &str) -> Option<PathBuf> {
    let known = ["de", "fr"].into_iter().find(|l| *l == language).unwrap_or("en");
    let foreign = game == GameId::S3 && known != "en";
    let of = |folder: PathBuf| -> Vec<(u8, PathBuf)> {
        let pages = |l: &str| copies::manual_pages(game, &folder, l);
        let pdf = find_manual(&folder, language).map(|p| (u8::from(foreign), p));
        let any = ["en", "de", "fr"].into_iter().find_map(pages).map(|p| (2, p));
        pages(known).map(|p| (0, p)).into_iter().chain(pdf).chain(any).collect()
    };
    copies.into_iter().flat_map(of).min_by_key(|m| m.0).map(|m| m.1)
}

fn find_manual(game: &Path, language: &str) -> Option<PathBuf> {
    // (the editions keep it in different folders)
    let own: &[&str] = match language {
        "de" => &["Handbuch"],
        "fr" => &["Handbook/french/Manual", "Handbook/french"],
        _ => &[],
    };
    // (The Settlers I and II have it beside the program, in one file for each language; III of GOG in one for all)
    let beside = |end: &str| {
        let files = std::fs::read_dir(game).ok()?;
        let name = files.flatten().filter_map(|f| f.file_name().into_string().ok()).find(|n| n.to_lowercase().ends_with(end))?;
        Some(game.join(name))
    };
    let first = match language {
        "de" => beside("manual-de.pdf"),
        "fr" => beside("manual-fr.pdf"),
        _ => None,
    };
    if let Some(found) = first.or_else(|| beside("manual-en.pdf")).or_else(|| beside("manual.pdf")) {
        return Some(found);
    }
    own.iter().chain(&["Manual", "Handbook/english", "Handbuch"]).find_map(|folder| {
        let files = std::fs::read_dir(game.join(folder)).ok()?;
        let name = best_manual(files.flatten().filter_map(|f| f.file_name().into_string().ok()))?;
        Some(game.join(folder).join(name))
    })
}

/// The one for the whole game, not those of the add-ons.
fn best_manual(names: impl Iterator<Item = String>) -> Option<String> {
    let pages = names.filter(|n| n.to_lowercase().ends_with(".pdf"));
    pages.min_by_key(|n| (!n.to_lowercase().contains("gold"), n.len(), n.clone()))
}

fn open(what: &std::ffi::OsStr) -> bool {
    // (no shell in between: what it is called with is one argument)
    let (program, first): (&str, &[&str]) = match () {
        _ if cfg!(windows) => ("rundll32", &["url.dll,FileProtocolHandler"]),
        _ if cfg!(target_os = "macos") => ("open", &[]),
        _ => ("xdg-open", &[]),
    };
    let mut c = std::process::Command::new(program);
    c.args(first).arg(what).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    match c.spawn() {
        Ok(mut child) => {
            // somebody has to ask how it ended, or it stays in the list of processes
            _ = std::thread::Builder::new().name("opened".into()).spawn(move || child.wait());
            true
        }
        Err(e) => {
            log::warn!("{program}: {e}");
            false
        }
    }
}

/// The system's clipboard. It is kept: on some systems the text is gone with
/// the program that put it there. (A script that goes through the pages has one of its own: that of whoever
/// works at this computer is none of its business.)
#[cfg(not(target_os = "android"))]
fn clipboard<T>(f: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>) -> Option<T> {
    use std::sync::Mutex;
    if std::env::var_os("WUSEL_PAGES").is_some_and(|s| !s.is_empty()) {
        return None;
    }
    static KEPT: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if kept.is_none() {
        *kept = arboard::Clipboard::new().inspect_err(|e| log::warn!("no clipboard: {e}")).ok();
    }
    f(kept.as_mut()?).inspect_err(|e| log::info!("clipboard: {e}")).ok()
}

/// What this program copied last, where there is no clipboard for us.
static OWN: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub fn copy(text: &str) {
    *OWN.lock().unwrap_or_else(|e| e.into_inner()) = text.to_owned();
    #[cfg(not(target_os = "android"))]
    clipboard(|c| c.set_text(text));
    #[cfg(target_os = "android")]
    if !crate::android::copy(text) {
        log::warn!("no clipboard: the text stays in the game");
    }
}

pub fn paste() -> String {
    #[cfg(not(target_os = "android"))]
    if let Some(t) = clipboard(|c| c.get_text()) {
        return t;
    }
    #[cfg(target_os = "android")]
    if let Some(t) = crate::android::paste() {
        return t;
    }
    OWN.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_of_the_whole_game() {
        let best = |names: &[&str]| super::best_manual(names.iter().map(|n| n.to_string()));
        assert_eq!(best(&["Addon Manual.pdf", "Manual.pdf", "tips.html"]).as_deref(), Some("Manual.pdf"));
        assert_eq!(best(&["Manual.pdf", "Gold Manual.pdf"]).as_deref(), Some("Gold Manual.pdf"));
        assert_eq!(best(&["tips.html"]), None);
    }

    /// Whatever is opened comes along into our copies.
    #[test]
    fn manuals_of_all_editions() {
        let top = std::env::temp_dir().join(format!("wusel-manuals-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&top);
        let made = |edition: &str, files: &[&str]| {
            for f in files {
                let p = top.join(edition).join(f);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, "x").unwrap();
            }
            top.join(edition)
        };
        let two = made("2", &["A - Manual-DE.pdf", "A - Manual-EN.pdf", "A - Manual-FR.pdf"]);
        let three = made("3", &["The - Manual.pdf", "MANUAL/main.htm"]);
        let four = made("4", &["Handbuch/Gold.pdf", "Handbook/english/Gold.pdf", "Handbook/french/Manual/Gold.pdf"]);
        let gold = made("gold", &["Manual/Gold Manual.pdf"]);
        let all = [
            (GameId::S2, &two, "de", "A - Manual-DE.pdf"), (GameId::S2, &two, "fr", "A - Manual-FR.pdf"), (GameId::S1, &two, "pl", "A - Manual-EN.pdf"),
            (GameId::S3, &three, "de", "The - Manual.pdf"),
            (GameId::S4, &four, "de", "Handbuch/Gold.pdf"), (GameId::S4, &four, "fr", "Handbook/french/Manual/Gold.pdf"), (GameId::S4, &four, "en", "Handbook/english/Gold.pdf"),
            (GameId::S4, &gold, "de", "Manual/Gold Manual.pdf"),
        ];
        for (game, folder, language, wanted) in all {
            assert_eq!(super::find_manual(folder, language), Some(folder.join(wanted)), "{wanted}");
            assert!(wusel_match::copies::is_needed(game, wanted), "{wanted}");
        }
        std::fs::remove_dir_all(&top).unwrap();
    }

    /// III: the pages of the History Edition in the player's language, GOG's PDF for everybody else, and one of
    /// them for whoever has only the other edition.
    #[test]
    fn manual_of_settlers_3() {
        let top = std::env::temp_dir().join(format!("wusel-manual-3-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&top);
        let pages = [("MANUAL", "E_ALLG"), ("MANUAL_EN", "EC_BASIC"), ("MANUAL_FR", "EC_BASIC")];
        let of = |edition: &str, name: &str| top.join(edition).join(name);
        for (place, known) in pages {
            std::fs::create_dir_all(of("he", place).join(known)).unwrap();
            std::fs::write(of("he", place).join("FR_START.HTM"), "x").unwrap();
        }
        std::fs::create_dir_all(of("gog", "MANUAL/ec_basic")).unwrap();
        std::fs::write(of("gog", "MANUAL/fr_start.htm"), "x").unwrap();
        std::fs::write(of("gog", "The Settlers III - Manual.pdf"), "x").unwrap();
        std::fs::create_dir_all(of("none", "GFX")).unwrap();
        let first = |place: &str| of("he", place).join("FR_START.HTM");
        let pdf = of("gog", "The Settlers III - Manual.pdf");
        let found = |copies: &[&str], language: &str| manual_among(GameId::S3, copies.iter().map(|c| top.join(c)).collect(), language);
        for (language, place) in [("de", "MANUAL"), ("en", "MANUAL_EN"), ("fr", "MANUAL_FR"), ("pl", "MANUAL_EN")] {
            for copies in [&["he"][..], &["he", "gog"], &["none", "he"]] {
                assert_eq!(found(copies, language), Some(first(place)), "{language} {copies:?}");
            }
            assert_eq!(found(&["gog"], language), Some(pdf.clone()), "{language}");
        }
        assert_eq!((found(&["gog", "he"], "de"), found(&["gog", "he"], "en")), (Some(first("MANUAL")), Some(pdf)));
        assert_eq!(found(&["none"], "de"), None);
        std::fs::remove_dir_all(&top).unwrap();
    }

    #[test]
    fn only_pages_of_the_web() {
        for bad in ["file:///etc/passwd", "calc.exe", "javascript:alert(1)", "https://a.example/ --x", "http://a\n.example", ""] {
            assert!(!super::web(bad), "{bad}");
        }
    }
}
