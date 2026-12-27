// SPDX-License-Identifier: GPL-3.0-or-later

//! The picture that the player's own edition of a game has on a desktop. Ubisoft Connect keeps those
//! of its games in a folder of its own, two of the History Editions have theirs in the program as
//! well, and GOG puts one beside the game. They are up to 256 pixels wide, so much finer than the
//! names in the files of the old games ([`crate::logo`]).

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use wusel_formats::{exe::Pe, guidat::ico, install, text::find_ci};
use wusel_formats_wl::sheet::Picture;
use wusel_input::draw::Image;
use wusel_match::GameId;

/// A History Edition as Ubisoft Connect knows it.
struct History {
    /// Its number there.
    product: u32,
    /// The icon's file: its name is the MD5 of what is in it.
    file: &'static str,
    /// The program that has the same one inside.
    program: Option<&'static str>,
}

fn history(game: GameId) -> Option<History> {
    let (product, file, program) = match game {
        GameId::S1 => (11662, "dcefba428b598de2144db663cd26234e.ico", Some("Siedler1.exe")),
        GameId::S2 => (11783, "bcb4d75511e459704f190cfb5c578853.ico", Some("TS2.exe")),
        GameId::S3 => (11784, "cce4d99b9ada86ae74b2cee5f64b6722.ico", None),
        GameId::S4 => (11785, "ed6fb39cee3147ed5fcd0b85b616cb3c.ico", None),
        GameId::Wl => return None,
    };
    Some(History { product, file, program })
}

/// Pixels: a smaller one would be no better than the name from the files.
const LEAST: u32 = 128;
/// Bytes: no icon and none of these programs is as large.
const MOST: u64 = 32 << 20;

/// `copies`: where the game is, the copy in use first. Ubisoft's comes before GOG's whichever copy
/// is in use, so that the games look alike beside each other wherever that is possible.
pub fn of(game: GameId, copies: &[PathBuf]) -> Option<Image> {
    let history = history(game)?;
    let told = registry::icon(history.product);
    // (the usual places are looked for only if it is nowhere else)
    let usual = std::iter::once_with(|| USUAL.iter().cloned()).flatten();
    find(&history, copies, told, usual)
}

fn find(history: &History, copies: &[PathBuf], told: Option<PathBuf>, usual: impl Iterator<Item = PathBuf>) -> Option<Image> {
    // (Ubisoft Connect has its games in `games/<game>` and their icons in `data`)
    let beside = copies.iter().filter_map(|c| Some(c.parent()?.parent()?.join("data")));
    let mut kept = told.into_iter().chain(beside.chain(usual).map(|folder| folder.join(history.file)));
    let program = |copy: &PathBuf| in_program(&find_ci(copy, history.program?)?);
    kept.find_map(|file| in_file(&file)).or_else(|| copies.iter().find_map(program)).or_else(|| copies.iter().find_map(|c| gog(c)))
}

/// Where Ubisoft Connect usually keeps them. Once: to look through the folders of Wine takes a moment.
static USUAL: LazyLock<Vec<PathBuf>> = LazyLock::new(|| {
    const PLACES: [&str; 2] = ["Program Files (x86)/Ubisoft/Ubisoft Game Launcher", "Program Files/Ubisoft/Ubisoft Game Launcher"];
    let drives = install::drives().into_iter().flat_map(|drive| PLACES.map(|place| drive.join(place)));
    registry::launcher().into_iter().chain(drives).map(|folder| folder.join("data")).filter(|folder| folder.is_dir()).collect()
});

/// `goggame-<number>.ico` in the folder of the game.
fn gog(copy: &Path) -> Option<Image> {
    let is_icon = |name: &str| name.starts_with("goggame-") && name.ends_with(".ico");
    let entries = std::fs::read_dir(copy).ok()?.flatten();
    let mut all: Vec<PathBuf> = entries.filter(|e| e.file_name().to_str().is_some_and(|n| is_icon(&n.to_lowercase()))).map(|e| e.path()).collect();
    all.sort();
    all.iter().find_map(|file| in_file(file))
}

fn read(file: &Path) -> Option<Vec<u8>> {
    let is_one = file.metadata().is_ok_and(|m| m.is_file() && m.len() <= MOST);
    is_one.then(|| std::fs::read(file).ok()).flatten()
}

fn in_file(file: &Path) -> Option<Image> {
    largest(&ico::pictures(&read(file)?))
}

fn in_program(file: &Path) -> Option<Image> {
    largest(&ico::of_program(&Pe::parse(&read(file)?).ok()?))
}

/// The first one that can be read, if it is large enough.
fn largest(all: &[&[u8]]) -> Option<Image> {
    let open = |data: &&[u8]| {
        let (w, h, rgba) = match data.starts_with(ico::PNG) {
            true => Picture::decode(data).ok().map(|p| (p.width, p.height, p.rgba))?,
            false => ico::bitmap(data)?,
        };
        Some(Image { w, h, rgba })
    };
    all.iter().find_map(open).filter(|i| i.w.min(i.h) >= LEAST)
}

/// What Ubisoft Connect tells Windows, for whoever has it or its games elsewhere.
#[cfg(windows)]
mod registry {
    use std::path::PathBuf;
    use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

    fn value(key: &str, name: &str) -> Option<String> {
        let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
        ["SOFTWARE\\WOW6432Node", "SOFTWARE"].iter().find_map(|base| machine.open_subkey(format!("{base}\\{key}")).ok()?.get_value(name).ok())
    }

    /// The icon of an installed game.
    pub fn icon(product: u32) -> Option<PathBuf> {
        value(&format!("Microsoft\\Windows\\CurrentVersion\\Uninstall\\Uplay Install {product}"), "DisplayIcon").map(PathBuf::from)
    }

    pub fn launcher() -> Option<PathBuf> {
        value("Ubisoft\\Launcher", "InstallDir").map(PathBuf::from)
    }
}

#[cfg(not(windows))]
mod registry {
    use std::path::PathBuf;

    pub fn icon(_product: u32) -> Option<PathBuf> {
        None
    }

    pub fn launcher() -> Option<PathBuf> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An icon of one colour, as wide and high as this.
    fn made_up(size: u32, colour: [u8; 4]) -> Vec<u8> {
        let head = [40, size, size * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0].map(u32::to_le_bytes).concat();
        let picture = [head, colour.repeat((size * size) as usize)].concat();
        let entry = [&[size as u8, size as u8, 0, 0, 1, 0, 32, 0][..], &(picture.len() as u32).to_le_bytes(), &22u32.to_le_bytes()].concat();
        [&[0, 0, 1, 0, 1, 0][..], &entry, &picture].concat()
    }

    /// Ubisoft's before GOG's, whichever copy is in use, and none that is broken or too small.
    #[test]
    fn whose_icon_it_is() {
        let dir = std::env::temp_dir().join(format!("wusel-icons-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&dir);
        let write = |file: &str, bytes: &[u8]| {
            let file = dir.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, bytes).unwrap();
        };
        let iii = history(GameId::S3).unwrap();
        let (gog, ubisoft, elsewhere) = (dir.join("gog/iii"), dir.join("connect/games/iii"), dir.join("elsewhere"));
        // (the colours: blue, green, red)
        write("gog/iii/GOGGAME-1.ICO", &made_up(128, [255, 0, 0, 255]));
        write("connect/games/iii/a", b"");
        let first = |copies: &[&PathBuf], told: Option<PathBuf>| {
            let copies: Vec<PathBuf> = copies.iter().map(|c| c.to_path_buf()).collect();
            find(&iii, &copies, told, [elsewhere.clone()].into_iter()).map(|i| (i.w, i.h, i.rgba[..4].to_vec()))
        };
        let blue = Some((128, 128, vec![0, 0, 255, 255]));
        assert_eq!(first(&[&ubisoft], None), None);
        assert_eq!(first(&[&ubisoft, &gog], None), blue);
        let ours = format!("connect/data/{}", iii.file);
        for bad in [&made_up(64, [0, 255, 0, 255])[..], &made_up(128, [0, 255, 0, 255])[..500], b"no icon"] {
            write(&ours, bad);
            assert_eq!(first(&[&gog, &ubisoft], None), blue);
        }
        write(&ours, &made_up(128, [0, 255, 0, 255]));
        assert_eq!(first(&[&gog, &ubisoft], None), Some((128, 128, vec![0, 255, 0, 255])));
        assert_eq!(first(&[&gog], None), blue);
        write(&format!("elsewhere/{}", iii.file), &made_up(128, [0, 0, 255, 255]));
        let red = Some((128, 128, vec![255, 0, 0, 255]));
        assert_eq!(first(&[&gog], None), red);
        assert_eq!(first(&[&ubisoft], Some(elsewhere.join(iii.file))), red);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The programs of the first two History Editions, if they are here, have theirs inside.
    #[test]
    fn of_the_programs() {
        for game in [GameId::S1, GameId::S2] {
            let history = history(game).unwrap();
            for copy in wusel_match::files::folders(game) {
                let Some(program) = find_ci(&copy, history.program.unwrap()) else { continue };
                let i = in_program(&program).unwrap_or_else(|| panic!("{}", program.display()));
                assert_eq!((i.w, i.h, i.rgba.len()), (256, 256, 256 * 256 * 4));
            }
        }
    }
}
