// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing for a computer without a graphics card: a virtual machine, a remote desktop, or one whose
//! driver does not work. What only makes the picture finer is left out, and nothing is drawn that is
//! there already.

use crate::options;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The processor draws, or a card that is only made up.
static NO_CARD: AtomicBool = AtomicBool::new(false);

/// Pictures a second: that many are enough, and the rest of the time belongs to the match.
const PICTURE: Duration = Duration::from_millis(33);

/// What these options are where drawing is simple: as if somebody had chosen it.
const INSTEAD: [(&str, i32); 7] =
    [("hd_graphics", 0), ("hd_ground", 0), ("sharpen", 0), ("smooth_pixels", 0), ("soft_pictures", 0), ("soft_fog", 0), ("view_3d", 0)];

/// The window is drawn with this.
pub fn card(info: &wgpu::AdapterInfo) {
    let none = is_none(info.device_type, &info.name);
    NO_CARD.store(none, Ordering::Relaxed);
    if none {
        log::info!("no graphics card of its own: {}, {:?}", info.name, info.device_type);
    }
}

fn is_none(kind: wgpu::DeviceType, name: &str) -> bool {
    // (OpenGL does not say what kind it is)
    const NAMES: [&str; 8] = ["llvmpipe", "softpipe", "swiftshader", "basic render", "gdi generic", "virgl", "svga3d", "virtio"];
    let name = name.to_lowercase();
    matches!(kind, wgpu::DeviceType::Cpu | wgpu::DeviceType::VirtualGpu) || NAMES.iter().any(|n| name.contains(n))
}

pub fn has_no_card() -> bool {
    NO_CARD.load(Ordering::Relaxed)
}

/// For [`measure`]: instead of the option.
static FORCED: AtomicU8 = AtomicU8::new(0);

/// Drawing is simple now. (Every picture asks, and so the sprites know it, too.)
pub fn on() -> bool {
    let forced = i32::from(FORCED.load(Ordering::Relaxed));
    let on = match if forced > 0 { forced } else { options::value("drawing") } {
        0 => has_no_card(),
        1 => false,
        _ => true,
    };
    wusel_gpu::sprite::plain(on);
    on
}

/// What an option is instead of what somebody has chosen.
pub fn instead(key: &str) -> Option<i32> {
    let (_, v) = INSTEAD.iter().find(|i| i.0 == key)?;
    on().then_some(*v)
}

/// A picture is in the window; the next one is not due yet.
pub fn shown() {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if on() {
        let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
        std::thread::sleep(last.map_or(Duration::ZERO, |l| PICTURE.saturating_sub(l.elapsed())));
        *last = Some(Instant::now());
    }
}

/// What [`measure`] asks for.
pub enum Do<'a> {
    Draw(&'a wgpu::TextureView),
    /// A thirtieth of a second goes by, and the view moves by so many pixels.
    Go(f32),
}

/// `WUSEL_DEBUG_PICTURES=<how many>` with `--shot`: what a picture costs, drawn as well as possible
/// and simply, while the view stands and while it moves. In processor time where the system tells it, which
/// says little with a graphics card and everything without one.
pub fn measure(gpu: &wusel_gpu::gpu::Gpu, format: wgpu::TextureFormat, size: (u32, u32), many: u32, mut play: impl FnMut(Do)) -> anyhow::Result<()> {
    let sheet = wusel_gpu::shot::Sheet::new(gpu, format, size);
    let view = sheet.view();
    let mut picture = |dx: f32| -> anyhow::Result<Duration> {
        play(Do::Go(dx));
        gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
        let before = worked();
        play(Do::Draw(&view));
        gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
        Ok(worked().saturating_sub(before))
    };
    println!("{} × {}, {}", size.0, size.1, gpu.name);
    // (in turn and several times: what else the machine does only ever adds something)
    const TURNS: usize = 4;
    const WAYS: [(u8, &str); 2] = [(1, "best"), (2, "simple")];
    const HOW: [(f32, &str); 2] = [(0.0, "stands"), (7.0, "moves")];
    let mut all: [[(Vec<Duration>, f32); 2]; 2] = Default::default();
    for turn in 0..=TURNS {
        for ((way, _), all) in WAYS.iter().zip(&mut all) {
            FORCED.store(*way, Ordering::Relaxed);
            options::changed();
            for ((dx, _), (took, new)) in HOW.iter().zip(all) {
                (0..5).try_for_each(|_| picture(*dx).map(drop))?;
                // (the first time everything is still being loaded)
                if turn == 0 {
                    continue;
                }
                for _ in 0..many.max(1) {
                    took.push(picture(*dx)?);
                }
                // (what a remote desktop has to send)
                let last = sheet.read(gpu)?;
                picture(*dx)?;
                *new += changed(&last, &sheet.read(gpu)?, size.0 as usize) / TURNS as f32;
            }
        }
    }
    for ((_, name), all) in WAYS.iter().zip(&mut all) {
        for ((_, how), (took, new)) in HOW.iter().zip(all) {
            took.sort_unstable();
            let ms = |at: usize| took[at].as_secs_f32() * 1000.0;
            println!("{name:>7} {how:>7}: {:6.1} ms a picture, at least {:6.1}, {:3.0} % of it new", ms(took.len() / 2), ms(0), *new * 100.0);
        }
    }
    FORCED.store(0, Ordering::Relaxed);
    Ok(())
}

/// How much of a picture differs from the one before it, in squares of 64 × 64 pixels.
fn changed(before: &[u8], now: &[u8], width: usize) -> f32 {
    let row = width * 4;
    let (mut all, mut new) = (0, 0);
    for (b, n) in before.chunks(row * 64).zip(now.chunks(row * 64)) {
        for x in (0..row).step_by(64 * 4) {
            let part = x..(x + 64 * 4).min(row);
            all += 1;
            new += i32::from(b.chunks(row).zip(n.chunks(row)).any(|(b, n)| b[part.clone()] != n[part.clone()]));
        }
    }
    new as f32 / all.max(1) as f32
}

/// The processor time of the whole program so far.
fn worked() -> Duration {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // SAFETY: it only fills in what is given
        let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        if unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut t) } == 0 {
            return Duration::new(t.tv_sec as u64, t.tv_nsec as u32);
        }
    }
    static START: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
    START.elapsed()
}

/// "By itself", and that this means simple here.
pub fn by_itself() -> String {
    let simple = if has_no_card() { format!(" ({})", tr!("opt-drawing-simple")) } else { String::new() };
    tr!("opt-drawing-itself") + &simple
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_new() {
        let before = vec![0u8; 130 * 70 * 4];
        let mut now = before.clone();
        assert_eq!(changed(&before, &now, 130), 0.0);
        // (three squares wide and two high)
        now[(69 * 130 + 129) * 4] = 1;
        assert_eq!(changed(&before, &now, 130), 1.0 / 6.0);
    }

    #[test]
    fn which_have_no_card() {
        use wgpu::DeviceType as D;
        assert!(is_none(D::Cpu, "llvmpipe (LLVM 20.1.2, 256 bits)") && is_none(D::Cpu, "Microsoft Basic Render Driver"));
        assert!(is_none(D::VirtualGpu, "Virtio-GPU Venus") && is_none(D::Other, "virgl (Mesa Intel Iris Xe)") && is_none(D::Other, "SVGA3D; build: RELEASE"));
        assert!(!is_none(D::IntegratedGpu, "Intel(R) Iris(R) Xe Graphics") && !is_none(D::Other, "Mali-G78") && !is_none(D::DiscreteGpu, "NVIDIA GeForce GTX 1060"));
        // the options are there
        assert!(INSTEAD.iter().all(|i| options::find(i.0).is_some()));
        // smooth pictures, however the games call them
        assert!(["smooth_pixels", "soft_pictures"].iter().all(|k| INSTEAD.contains(&(*k, 0))));
    }
}
