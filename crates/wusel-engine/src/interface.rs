// SPDX-License-Identifier: GPL-3.0-or-later

//! With which interface of the system the window is drawn: what the settings say, or the first that
//! works. A start that ends or hangs before the first pictures are seen is remembered in a file
//! beside the settings, and from then on another interface is used, until somebody chooses again.

use crate::gpu::Gpu;
use crate::settings::{self, Settings};
use anyhow::Result;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use wgpu::Backends;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;
use wusel_formats::home::{Lock, lock};

/// Its word in the settings, and what is asked for.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Way(&'static str, Backends);

/// The driver library chooses among those that the system has first of all.
const FIRST: Way = Way("first", Backends::PRIMARY);
const VULKAN: Way = Way("vulkan", Backends::VULKAN);
const DX12: Way = Way("dx12", Backends::DX12);
const GL: Way = Way("gl", Backends::GL);

/// In the order in which they are tried.
const WAYS: &[Way] = if cfg!(windows) {
    &[FIRST, DX12, VULKAN, GL]
} else if cfg!(target_vendor = "apple") {
    &[FIRST]
} else {
    &[VULKAN, GL]
};

/// The values of the option, after "by itself".
const WORDS: [&str; 3] = ["vulkan", "gl", "dx12"];

/// So many pictures were seen: it works.
const ENOUGH: u8 = 3;
/// Another copy of the program that still has not drawn after this time hangs.
const HANGS: Duration = Duration::from_secs(30);

/// What the window is drawn with.
static USED: Mutex<Option<wgpu::Backend>> = Mutex::new(None);
/// It is another one than before, since the last start did not get anywhere.
static CHANGED: Mutex<bool> = Mutex::new(false);

/// So many values the option has here (1: there is nothing to choose).
pub fn choices() -> usize {
    1 + WORDS.iter().take_while(|w| WAYS.iter().any(|x| x.0 == **w)).count()
}

pub fn value(s: &Settings) -> i32 {
    WORDS[..choices() - 1].iter().position(|w| s.graphics == *w).map_or(0, |n| n as i32 + 1)
}

/// Whatever went wrong before gets another chance.
pub fn choose(v: i32, s: &mut Settings) {
    s.graphics = usize::try_from(v - 1).ok().and_then(|n| WORDS.get(n)).copied().unwrap_or_default().into();
    s.graphics_failed.clear();
}

fn name(b: wgpu::Backend) -> &'static str {
    match b {
        wgpu::Backend::Vulkan => "Vulkan",
        wgpu::Backend::Dx12 => "Direct3D 12",
        wgpu::Backend::Gl => "OpenGL",
        wgpu::Backend::Metal => "Metal",
        _ => "",
    }
}

/// "By itself", and which one that is, if it is that.
pub fn by_itself() -> String {
    let now = USED.lock().unwrap_or_else(PoisonError::into_inner).filter(|_| value(&settings::get()) == 0);
    tr!("opt-graphics-system") + &now.map(|b| format!(" ({})", name(b))).unwrap_or_default()
}

/// The last start did not get as far as a picture: this is used instead now.
pub fn instead() -> Option<&'static str> {
    let changed = *CHANGED.lock().unwrap_or_else(PoisonError::into_inner);
    USED.lock().unwrap_or_else(PoisonError::into_inner).filter(|_| changed).map(name)
}

/// The chosen one, then the others; those that failed only if there is nothing else.
fn order(ways: &[Way], chosen: &str, failed: &[String]) -> Vec<Way> {
    let mut all: Vec<Way> = ways.iter().filter(|w| w.0 == chosen).chain(ways.iter().filter(|w| w.0 != chosen)).copied().collect();
    let has = |w: &str| failed.iter().any(|f| f == w);
    // (one that chooses by itself would choose the same again)
    let good = |w: &Way| !has(w.0) && !(*w == FIRST && ways.len() > 1 && !failed.is_empty());
    if all.iter().any(good) {
        all.retain(good);
    }
    all
}

// ---- a start that gets nowhere ----

fn file() -> PathBuf {
    crate::paths::user_dir().join("graphics-start")
}

/// Behind the word in the note: a picture was seen already, for the first time or again.
const SEEN: [&str; 2] = ["seen", "seen again"];

/// What a note says that is still there: the interface that failed, and whether the next time counts.
/// Without any picture that is clear at once. After the first one it may also be that somebody
/// did not want to wait until everything is loaded: it takes two such starts, one after the other.
fn says(note: &str) -> (Option<String>, bool) {
    match note.trim().split_once(' ') {
        None => (Some(note.trim().to_owned()).filter(|w| !w.is_empty()), false),
        Some((word, how)) if how == SEEN[1] => (Some(word.to_owned()), false),
        Some(_) => (None, true),
    }
}

/// A start until its first pictures are seen.
#[derive(Default)]
pub(crate) struct Begun {
    /// Nobody else notes anything meanwhile. `None`: another copy does, or it is over.
    only: Option<std::fs::File>,
    pictures: u8,
    /// The last start ended after its first picture.
    doubt: bool,
}

impl Begun {
    /// What the last one tried when it ended; nothing, if it got through.
    fn new() -> (Self, Option<String>) {
        let left = || says(&std::fs::read_to_string(file()).unwrap_or_default());
        match lock(&file().with_extension("lock")) {
            Lock::Ours(only) => {
                let (failed, doubt) = left();
                (Self { only: Some(only), pictures: 0, doubt }, failed)
            }
            Lock::Taken => {
                let age = std::fs::metadata(file()).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
                (Self::default(), left().0.filter(|_| age.is_some_and(|a| a > HANGS)))
            }
            Lock::Impossible => (Self::default(), None),
        }
    }

    fn tries(&self, word: &str) {
        if self.only.is_some() {
            _ = std::fs::write(file(), word);
        }
    }

    /// A picture is in the window.
    pub fn seen(&mut self) {
        if self.only.is_some() {
            self.pictures += 1;
            if self.pictures >= ENOUGH {
                self.over();
            } else if self.pictures == 1
                && let Ok(word) = std::fs::read_to_string(file())
            {
                _ = std::fs::write(file(), format!("{} {}", word.trim(), SEEN[usize::from(self.doubt)]));
            }
        }
    }

    /// It works, or ended for another reason.
    pub fn over(&mut self) {
        if let Some(only) = self.only.take() {
            _ = std::fs::remove_file(file());
            drop(only);
        }
    }
}

impl Drop for Begun {
    fn drop(&mut self) {
        // (a fall may be about the pictures: `fell` knows)
        if !std::thread::panicking() {
            self.over();
        }
    }
}

/// The program falls over: `what` and where. Whatever is not about the pictures says nothing about
/// the interface.
pub fn fell(what: &str) {
    if !["wgpu", "naga"].iter().any(|w| what.contains(w)) && file().exists() {
        _ = std::fs::remove_file(file());
    }
}

// ---- the window's surface ----

/// The first of them that works; one that draws without a card only if no other has one.
pub(crate) fn open(window: &Arc<Window>, el: &ActiveEventLoop) -> Result<(wgpu::Surface<'static>, Gpu, Begun)> {
    let with = |backends: Option<Backends>, tried: &dyn Fn(&str)| -> Result<(wgpu::Surface<'static>, Gpu)> {
        let instance = Gpu::instance_of(Some(Box::new(el.owned_display_handle())), backends);
        let surface = instance.create_surface(window.clone())?;
        let gpu = Gpu::on(Some(&surface), instance, &|b| tried(word(b)))?;
        Ok((surface, gpu))
    };
    let set = |gpu: &Gpu| {
        let info = gpu.adapter.get_info();
        crate::simple::card(&info);
        *USED.lock().unwrap_or_else(PoisonError::into_inner) = Some(info.backend);
    };
    // (somebody is trying something out)
    if Backends::from_env().is_some() {
        let (surface, gpu) = with(None, &|_| {})?;
        set(&gpu);
        return Ok((surface, gpu, Begun::default()));
    }
    let (begun, left) = Begun::new();
    if let Some(way) = left {
        log::warn!("the last start got no picture with {way:?}");
        settings::update(|s| {
            if !s.graphics_failed.contains(&way) {
                s.graphics_failed.push(way);
            }
        });
        *CHANGED.lock().unwrap_or_else(PoisonError::into_inner) = WAYS.len() > 1;
    }
    let s = settings::get();
    let mut slow = None;
    let mut first = None;
    for way in order(WAYS, &s.graphics, &s.graphics_failed) {
        begun.tries(way.0);
        match with(Some(way.1), &|w| begun.tries(w)) {
            Ok(got) => {
                let card = got.1.adapter.get_info().device_type != wgpu::DeviceType::Cpu;
                if card || way.0 == s.graphics {
                    set(&got.1);
                    return Ok((got.0, got.1, begun));
                }
                slow = slow.or(Some(got));
            }
            Err(e) => {
                log::warn!("{}: {e:#}", way.0);
                first = first.or(Some(e));
            }
        }
    }
    match (slow, first) {
        (Some((surface, gpu)), _) => {
            begun.tries(word(gpu.adapter.get_info().backend));
            set(&gpu);
            Ok((surface, gpu, begun))
        }
        (None, e) => Err(e.unwrap_or_else(|| anyhow::anyhow!("no suitable GPU adapter"))),
    }
}

fn word(b: wgpu::Backend) -> &'static str {
    match b {
        wgpu::Backend::Vulkan => VULKAN.0,
        wgpu::Backend::Dx12 => DX12.0,
        wgpu::Backend::Gl => GL.0,
        _ => FIRST.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_did_not_want_to_wait() {
        let failed = |w: &str| (Some(w.to_owned()), false);
        assert_eq!(says("vulkan\n"), failed("vulkan"));
        assert_eq!(says(&format!("vulkan {}", SEEN[0])), (None, true));
        assert_eq!(says(&format!("vulkan {}", SEEN[1])), failed("vulkan"));
        assert_eq!(says(""), (None, false));
    }

    #[test]
    fn another_one_after_a_failure() {
        let words = |ways: &[Way], chosen: &str, failed: &[&str]| -> Vec<&str> {
            let failed: Vec<String> = failed.iter().map(|f| f.to_string()).collect();
            order(ways, chosen, &failed).iter().map(|w| w.0).collect()
        };
        let windows = [FIRST, DX12, VULKAN, GL];
        assert_eq!(words(&windows, "", &[]), ["first", "dx12", "vulkan", "gl"]);
        assert_eq!(words(&windows, "gl", &[]), ["gl", "first", "dx12", "vulkan"]);
        // it hung before anybody knew which one it was, or with one of them
        assert_eq!(words(&windows, "", &["first"]), ["dx12", "vulkan", "gl"]);
        assert_eq!(words(&windows, "", &["vulkan"]), ["dx12", "gl"]);
        assert_eq!(words(&windows, "vulkan", &["vulkan", "dx12"]), ["gl"]);
        // nothing works: from the beginning
        assert_eq!(words(&windows, "", &["vulkan", "dx12", "gl"]), ["first", "dx12", "vulkan", "gl"]);
        assert_eq!(words(&[VULKAN, GL], "", &["vulkan"]), ["gl"]);
        assert_eq!(words(&[FIRST], "", &["first"]), ["first"]);
    }
}
