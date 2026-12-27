// SPDX-License-Identifier: GPL-3.0-or-later

//! A film of a replay: what is seen and heard in the window, from one press to the next, as an MP4
//! file. The pictures go to ffmpeg, which the player has installed or put beside the program; there
//! is no encoder in here. The bar of the replay is not in the picture
//! ([`crate::home::playback::Playback::render`] calls [`take`] before it draws it).

use crate::gpu::Gpu;
use crate::paths;
use anyhow::{Context, Result, ensure};
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::Instant;
use wusel_sound::tape;

/// Pictures a second.
const RATE: u32 = 30;
/// So many may be on their way to ffmpeg; if it is slower than that, some are shown longer.
const WAITING: usize = 6;
/// After so many pictures of the window without one of a replay, that is over.
const MISSED: u32 = 4;

/// What ffmpeg can make films with, the best first, and how.
const ENCODERS: [(&str, &[&str]); 5] = [
    ("libx264", &["-preset", "veryfast", "-crf", "20"]),
    ("h264_videotoolbox", &["-b:v", "12M"]),
    ("h264_mf", &["-b:v", "12M"]),
    ("libopenh264", &["-b:v", "12M"]),
    ("mpeg4", &["-q:v", "3"]),
];

enum State {
    Off,
    /// From the next picture on.
    Wanted,
    On(Film),
}

struct Film {
    started: Instant,
    size: (u32, u32),
    /// The number of the next picture.
    next: u64,
    missed: u32,
    /// Buffers that are free again, and how many there are.
    free: Receiver<wgpu::Buffer>,
    made: usize,
    to: Sender<Part>,
    gpu: Gpu,
}

/// One that can be read; the one before it is shown so many times more.
struct Picture {
    data: wgpu::Buffer,
    before: u64,
}

enum Part {
    Picture(Picture),
    /// The end: the last one is seen so many times more.
    Still(u64),
}

static STATE: Mutex<State> = Mutex::new(State::Off);
/// Who writes it, or has written the last one.
static WRITER: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
/// How it ended, for a line on the screen.
static NEWS: Mutex<Option<String>> = Mutex::new(None);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The button is there: on a phone there is no ffmpeg.
pub fn offered() -> bool {
    !cfg!(target_os = "android") && crate::options::on("replay_film")
}

/// The window's pictures have to be read.
pub fn is_on() -> bool {
    !matches!(*lock(&STATE), State::Off)
}

/// For so many seconds.
pub fn runs() -> Option<u64> {
    match &*lock(&STATE) {
        State::On(f) => Some(f.started.elapsed().as_secs()),
        State::Wanted => Some(0),
        State::Off => None,
    }
}

pub fn news() -> Option<String> {
    lock(&NEWS).take()
}

/// Somebody presses the button: it begins, or ends.
pub fn press() {
    if is_on() {
        return stop();
    }
    if lock(&WRITER).as_ref().is_some_and(|w| !w.is_finished()) {
        return tell(tr!("film-writes"));
    }
    if program().is_none() {
        return tell(tr!("film-no-program", folder = paths::user_dir().display().to_string().as_str()));
    }
    *lock(&STATE) = State::Wanted;
}

fn tell(text: String) {
    *lock(&NEWS) = Some(text);
}

/// The film ends here; the file is there a moment later.
fn stop() {
    let state = std::mem::replace(&mut *lock(&STATE), State::Off);
    if let State::On(f) = state {
        // (the last pictures are handed over)
        _ = f.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        // (and the last one is seen until now)
        _ = f.to.send(Part::Still(f.due().saturating_sub(f.next)));
    }
}

/// The window has shown a picture: with a replay in it, or not.
pub fn shown() {
    let over = match &mut *lock(&STATE) {
        State::On(f) => {
            f.missed += 1;
            f.missed > MISSED
        }
        _ => false,
    };
    if over {
        stop();
    }
}

/// The program ends: a film is finished first.
pub fn finish() {
    stop();
    if let Some(w) = lock(&WRITER).take() {
        _ = w.join();
    }
    if let Some(text) = news() {
        log::info!("{text}");
    }
}

/// What the window shows of a replay is drawn: into the film with it, if it is time for a picture.
pub fn take(gpu: &Gpu, view: &wgpu::TextureView) {
    let texture = view.texture();
    if !is_on() || !texture.usage().contains(wgpu::TextureUsages::COPY_SRC) {
        return;
    }
    let size = (texture.width(), texture.height());
    let mut state = lock(&STATE);
    if matches!(*state, State::Wanted) {
        *state = match Film::new(gpu, size, texture.format()) {
            Ok(f) => State::On(f),
            Err(e) => {
                tell(tr!("film-failed", error = format!("{e:#}").as_str()));
                State::Off
            }
        };
    }
    let State::On(film) = &mut *state else { return };
    // (a film has one size)
    if film.size != size {
        drop(state);
        return stop();
    }
    film.missed = 0;
    film.picture(gpu, texture);
}

impl Film {
    fn new(gpu: &Gpu, size: (u32, u32), format: wgpu::TextureFormat) -> Result<Self> {
        use wgpu::TextureFormat as F;
        let order = match format {
            F::Bgra8Unorm | F::Bgra8UnormSrgb => "bgra",
            F::Rgba8Unorm | F::Rgba8UnormSrgb => "rgba",
            other => anyhow::bail!("{other:?}"),
        };
        let reel = Reel::new(&program().context("ffmpeg")?, &paths::film(), size, order)?;
        let started = reel.started;
        let ((to, pictures), (back, free)) = (channel(), channel());
        tape::keep(true);
        let writer = std::thread::Builder::new().name("film".into()).spawn(move || {
            let text = match write(reel, &pictures, &back) {
                Ok(path) => tr!("film-saved", file = path.display().to_string().as_str()),
                Err(e) => tr!("film-failed", error = format!("{e:#}").as_str()),
            };
            log::info!("{text}");
            tell(text);
        })?;
        *lock(&WRITER) = Some(writer);
        Ok(Self { started, size, next: 0, missed: 0, free, made: 0, to, gpu: gpu.clone() })
    }

    /// The number of the picture that belongs to this moment.
    fn due(&self) -> u64 {
        self.started.elapsed().as_millis() as u64 * u64::from(RATE) / 1000
    }

    fn picture(&mut self, gpu: &Gpu, texture: &wgpu::Texture) {
        let due = self.due();
        if due < self.next {
            return;
        }
        let row = row_of(self.size.0);
        let buffer = self.free.try_recv().ok().or_else(|| {
            (self.made < WAITING).then(|| {
                self.made += 1;
                gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("film"),
                    size: u64::from(row) * u64::from(self.size.1),
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                })
            })
        });
        let Some(data) = buffer else { return };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &data,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            texture.size(),
        );
        gpu.queue.submit([enc.finish()]);
        let (to, picture) = (self.to.clone(), Picture { data: data.clone(), before: due - self.next });
        self.next = due + 1;
        data.slice(..).map_async(wgpu::MapMode::Read, move |done| {
            if done.is_ok() {
                _ = to.send(Part::Picture(picture));
            }
        });
    }
}

/// Bytes from one line of a picture to the next.
fn row_of(width: u32) -> u32 {
    (width * 4).next_multiple_of(256)
}

/// Until there are no more pictures.
fn write(mut reel: Reel, pictures: &Receiver<Part>, back: &Sender<wgpu::Buffer>) -> Result<PathBuf> {
    let mut wrong = Ok(());
    for part in pictures {
        let p = match part {
            Part::Picture(p) => p,
            Part::Still(many) => {
                wrong = wrong.and_then(|()| reel.again(many));
                continue;
            }
        };
        // (after a fault the rest only passes)
        if wrong.is_ok() {
            wrong = p.data.slice(..).get_mapped_range().context("picture").and_then(|d| reel.picture(&d, p.before));
            wrong = wrong.and_then(|()| reel.sounds(tape::take()));
        }
        p.data.unmap();
        _ = back.send(p.data);
    }
    let last = tape::take();
    tape::keep(false);
    reel.finish(wrong.map(|()| last))
}

// ---- the file ----

/// A film that is being written: ffmpeg gets the pictures, the sounds go into files of their own,
/// and in the end both come together.
struct Reel {
    ffmpeg: PathBuf,
    child: Child,
    started: Instant,
    size: (u32, u32),
    /// The last picture without what is between its lines.
    last: Vec<u8>,
    path: PathBuf,
    tracks: Vec<Track>,
}

/// What one output of the program plays.
struct Track {
    line: usize,
    rate: u32,
    file: BufWriter<File>,
    path: PathBuf,
    frames: u64,
    loud: bool,
}

impl Reel {
    fn new(ffmpeg: &Path, path: &Path, size: (u32, u32), order: &str) -> Result<Self> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let can = heard(program_with(ffmpeg).arg("-encoders"))?;
        let has = |name: &str| can.lines().any(|l| l.split_whitespace().nth(1) == Some(name));
        let (encoder, how) = ENCODERS.iter().find(|e| has(e.0)).context("ffmpeg has no encoder for it")?;
        // (half of them are enough: the match needs some itself)
        let threads = (std::thread::available_parallelism().map_or(2, usize::from) / 2).max(1);
        let mut c = program_with(ffmpeg);
        c.args(["-y", "-f", "rawvideo", "-pix_fmt", order]).arg("-s").arg(format!("{}x{}", size.0, size.1));
        c.arg("-r").arg(RATE.to_string()).args(["-i", "pipe:0"]);
        // (its films have an even number of pixels each way)
        c.args(["-vf", "crop=trunc(iw/2)*2:trunc(ih/2)*2:0:0,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p"]);
        c.args(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"]);
        c.args(["-c:v", *encoder]).args(*how).arg("-threads").arg(threads.to_string()).arg(pictures_of(path));
        log::info!("a film: {encoder}, {}x{}, {}", size.0, size.1, path.display());
        let child = c.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().context("ffmpeg")?;
        Ok(Self { ffmpeg: ffmpeg.into(), child, started: Instant::now(), size, last: Vec::new(), path: path.into(), tracks: Vec::new() })
    }

    /// `data`: its lines, each as long as [`row_of`] says.
    fn picture(&mut self, data: &[u8], before: u64) -> Result<()> {
        self.again(before)?;
        self.last.clear();
        for line in data.chunks_exact(row_of(self.size.0) as usize) {
            self.last.extend_from_slice(&line[..self.size.0 as usize * 4]);
        }
        self.again(1)
    }

    /// So many times what was there last.
    fn again(&mut self, many: u64) -> Result<()> {
        let to = self.child.stdin.as_mut().context("ffmpeg")?;
        for _ in 0..if self.last.is_empty() { 0 } else { many } {
            to.write_all(&self.last)?;
        }
        Ok(())
    }

    fn sounds(&mut self, heard: Vec<tape::Heard>) -> Result<()> {
        for h in heard {
            let n = match self.tracks.iter().position(|t| t.line == h.line) {
                Some(n) => n,
                None => {
                    let path = self.path.with_extension(format!("sound{}", self.tracks.len()));
                    let file = BufWriter::new(File::create(&path)?);
                    self.tracks.push(Track { line: h.line, rate: h.rate, file, path, frames: 0, loud: false });
                    self.tracks.len() - 1
                }
            };
            let track = &mut self.tracks[n];
            // where it was not there, or not yet, there is silence
            let due = (h.at.saturating_duration_since(self.started).as_secs_f64() * f64::from(track.rate)) as u64;
            let there = track.frames + h.samples.len() as u64 / 2;
            if due > there + u64::from(track.rate) / 4 || track.frames == 0 {
                let missing = due.saturating_sub(there);
                std::io::copy(&mut std::io::repeat(0).take(missing * 8), &mut track.file)?;
                track.frames += missing;
            }
            for s in &h.samples {
                track.file.write_all(&s.to_le_bytes())?;
            }
            track.frames += h.samples.len() as u64 / 2;
            track.loud |= h.samples.iter().any(|s| s.abs() > 0.0005);
        }
        Ok(())
    }

    /// `last`: the last sounds, or what has gone wrong.
    fn finish(mut self, last: Result<Vec<tape::Heard>>) -> Result<PathBuf> {
        let last = last.and_then(|l| self.sounds(l));
        drop(self.child.stdin.take());
        let mut said = String::new();
        if let Some(mut e) = self.child.stderr.take() {
            _ = e.read_to_string(&mut said);
        }
        let done = self.child.wait()?.success();
        let pictures = pictures_of(&self.path);
        let files: Vec<PathBuf> = self.tracks.iter().map(|t| t.path.clone()).chain([pictures.clone()]).collect();
        let all = last.and_then(|()| {
            ensure!(done, "ffmpeg: {}", said.lines().last().unwrap_or_default());
            self.together(&pictures)
        });
        for f in files {
            _ = std::fs::remove_file(f);
        }
        // (what ffmpeg said tells more than a pipe that is closed)
        all.map_err(|e| if done || said.trim().is_empty() { e } else { e.context(said.trim().to_owned()) })?;
        Ok(self.path)
    }

    /// The pictures and what was heard.
    fn together(&mut self, pictures: &Path) -> Result<()> {
        for t in &mut self.tracks {
            t.file.flush()?;
        }
        let loud: Vec<&Track> = self.tracks.iter().filter(|t| t.loud).collect();
        let mut c = program_with(&self.ffmpeg);
        c.arg("-y").arg("-i").arg(pictures);
        for t in &loud {
            c.args(["-f", "f32le", "-ac", "2", "-ar"]).arg(t.rate.to_string()).arg("-i").arg(&t.path);
        }
        c.args(["-map", "0:v"]);
        match loud.len() {
            0 => {}
            1 => _ = c.args(["-map", "1:a"]),
            n => {
                let of: String = (1..=n).map(|i| format!("[{i}:a]")).collect();
                c.arg("-filter_complex").arg(format!("{of}amix=inputs={n}:normalize=0[a]")).args(["-map", "[a]"]);
            }
        }
        c.args(["-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"]).arg(&self.path);
        heard(&mut c).map(|_| ())
    }
}

fn pictures_of(path: &Path) -> PathBuf {
    path.with_extension("pictures.mp4")
}

// ---- ffmpeg ----

/// Where it is: beside the program, in our own folder, or where the system has its programs.
fn program() -> Option<PathBuf> {
    static FOUND: Mutex<Option<PathBuf>> = Mutex::new(None);
    let mut found = lock(&FOUND);
    if found.is_none() {
        let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
        let near = [wusel_formats::home::program_folder(), Some(paths::user_dir())].into_iter().flatten().map(|f| f.join(name));
        // (a program that is opened on a Mac does not know where Homebrew puts its own)
        let usual = if cfg!(target_os = "macos") { &["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"][..] } else { &[] };
        let there = near.chain(usual.iter().map(PathBuf::from)).filter(|p| p.is_file()).chain([name.into()]);
        *found = there.into_iter().find(|p| heard(program_with(p).arg("-version")).is_ok());
    }
    found.clone()
}

fn program_with(ffmpeg: &Path) -> Command {
    let mut c = Command::new(ffmpeg);
    c.args(["-hide_banner", "-loglevel", "error"]);
    #[cfg(windows)]
    {
        // no window of its own
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

/// What it writes, if it ends well.
fn heard(c: &mut Command) -> Result<String> {
    let out = c.stdin(Stdio::null()).output()?;
    ensure!(out.status.success(), "ffmpeg: {}", String::from_utf8_lossy(&out.stderr).trim());
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Three seconds of pictures, some of them late or missing, and a sound that begins after the first of them.
    #[test]
    fn pictures_and_sound_become_a_film() {
        let Some(ffmpeg) = program() else {
            eprintln!("no ffmpeg: skipped");
            return;
        };
        let folder = std::env::temp_dir().join(format!("wusel-film-{}", std::process::id()));
        let path = folder.join("a film.mp4");
        let (w, h) = (321u32, 200u32);
        let mut reel = Reel::new(&ffmpeg, &path, (w, h), "bgra").unwrap();
        let started = reel.started;
        for n in 0..30u8 {
            let picture: Vec<u8> = (0..row_of(w) * h).map(|i| (i as u8).wrapping_add(n * 8)).collect();
            reel.picture(&picture, u64::from(n > 0)).unwrap();
        }
        // (nothing new is drawn for a second)
        reel.again(30).unwrap();
        let tone: Vec<f32> = (0..48_000 * 2).map(|i| ((i / 2) as f32 * 0.05).sin() * 0.3).collect();
        let at = started + Duration::from_secs(2);
        reel.sounds(vec![tape::Heard { line: 7, rate: 48_000, samples: tone, at }]).unwrap();
        assert_eq!(reel.tracks[0].frames, 96_000, "a second of silence, and the sound");
        let silent = tape::Heard { line: 8, rate: 44_100, samples: vec![0.0; 200], at };
        assert_eq!(reel.finish(Ok(vec![silent])).unwrap(), path);
        let left: Vec<_> = std::fs::read_dir(&folder).unwrap().flatten().map(|f| f.file_name()).collect();
        assert_eq!(left, ["a film.mp4"]);
        // (what it says about a file goes where faults go)
        let said = Command::new(&ffmpeg).arg("-i").arg(&path).output().unwrap().stderr;
        let said = String::from_utf8_lossy(&said).into_owned();
        assert!(said.contains("320x200") && said.contains("Audio: aac") && said.contains("30 fps"), "{said}");
        assert!(["00:00:02.9", "00:00:03.0"].iter().any(|d| said.contains(d)), "{said}");
        _ = std::fs::remove_dir_all(folder);
    }
}
