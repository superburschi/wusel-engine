//! The films of the games, read by our own decoders (`wusel_formats::film`) on a background thread,
//! shown letterboxed in the window, their sound played as a mixer stream. Whatever somebody presses
//! ends a film.

use crate::audio::music::Resampler;
use crate::audio::Audio;
use crate::gpu::Gpu;
use wusel_formats::film::{Film, Picture};
use wusel_input::device::{EventKind, TouchPhase};
use wusel_input::key::Key;
use wusel_match::{GameId, files};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// Video table: German (`Video\`), English, French (`VideoFR\`).
const NAMES: [(&str, &str, &str); 11] = [
    ("Video/S4.bik", "VideoEN/Vorintro_US.bik", "VideoFR/S4.bik"),
    ("Video/BB_Logo.bik", "Video/BB_Logo.bik", "Video/BB_Logo.bik"),
    ("Video/Intro.bik", "VideoEN/Intro_US.bik", "VideoFR/Intro.bik"),
    ("Video/Cut1.bik", "VideoEN/Cut01.bik", "VideoFR/Cut1.bik"),
    ("Video/Cut2.bik", "VideoEN/Cut02.bik", "VideoFR/Cut2.bik"),
    ("Video/Cut3.bik", "VideoEN/Cut03.bik", "VideoFR/Cut3.bik"),
    ("Video/Extro.bik", "VideoEN/extro_US.bik", "VideoFR/Extro.bik"),
    ("Video/UbiSoft_Logo.bik", "Video/UbiSoft_Logo.bik", "Video/UbiSoft_Logo.bik"),
    ("Video/TroIntro.bik", "VideoEN/TroIntro.bik", "VideoFR/TroIntro.bik"),
    ("Video/TroScen5.bik", "VideoEN/TroScen5.bik", "VideoFR/TroScen5.bik"),
    ("Video/TroExtro.bik", "VideoEN/TroExtro.bik", "VideoFR/TroExtro.bik"),
];

/// What Settlers IV begins with: Ubisoft logo, Blue Byte logo, pre-intro.
const FIRST: [usize; 3] = [7, 1, 0];

/// The film a game begins with. It does not run by itself: whoever wants to see it asks for it in the
/// menu of its game, or goes to the first mission. `None`: this copy of the game has none.
pub fn intro(game: GameId) -> Option<Vec<PathBuf>> {
    if game == GameId::S4 {
        let folder = files::folder(game)?;
        let all: Vec<PathBuf> = FIRST.into_iter().filter_map(|i| path(&folder, i)).collect();
        return (!all.is_empty()).then_some(all);
    }
    let of_2 = |language| format!("VIDEO/INTRO_{language}.avi");
    let names = match game {
        GameId::S1 => vec!["intro.wmv".into()],
        GameId::S2 => {
            let own = match crate::settings::language().0 {
                1 => "GE",
                2 => "FR",
                _ => "EN",
            };
            vec![of_2(own), of_2("EN"), of_2("GE"), "VIDEO/INTRO.SMK".into()]
        }
        GameId::S3 => names_of_3("S3/ADD/001", "01_00_00.DAT"),
        _ => return None,
    };
    Some(vec![find(game, &names)?])
}

/// Settlers III has its films in German, those in other languages in folders beside them. (An edition
/// with only one language has that there.)
fn names_of_3(folder: &str, name: &str) -> Vec<String> {
    let folders: &[&str] = match crate::settings::language().0 {
        1 => &["", "EN/"],
        2 => &["FR/", "EN/", ""],
        _ => &["EN/", ""],
    };
    folders.iter().map(|f| format!("{folder}/{f}{name}")).collect()
}

/// The first of these files that there is; a copy of the game that has it in the player's language
/// goes first.
fn find(game: GameId, names: &[String]) -> Option<PathBuf> {
    let copies = wusel_match::lends::films(game, &files::folder(game)?, crate::settings::language().0);
    copies.iter().find_map(|copy| names.iter().find_map(|n| crate::audio::music::find_ci(copy, n)))
}

/// The video file for table index `i` in the current language; falls back
/// to the other folders (the Gold Edition has only `Video\`, in English). A
/// copy of the game that has it in this language goes first.
pub fn path(game_dir: &Path, i: usize) -> Option<PathBuf> {
    let (de, en, fr) = *NAMES.get(i)?;
    let first = match crate::settings::language().0 {
        1 => de,
        2 => fr,
        _ => en,
    };
    let en_in_video = en.replace("VideoEN/", "Video/");
    let copies = wusel_match::lends::films(GameId::S4, game_dir, crate::settings::language().0);
    copies.iter().find_map(|copy| [first, en, &en_in_video, de].into_iter().find_map(|rel| crate::audio::music::find_ci(copy, rel)))
}

/// The film that comes before a mission, both named as the menu names them (`s4:dark`, `1`): whoever
/// starts it from there sees it first. `None`: it has none, nobody wants to see any, or nothing here
/// has it.
pub fn before(campaign: &str, mission: &str) -> Option<Vec<PathBuf>> {
    of(campaign, mission, false).filter(|_| enabled())
}

/// The same for whoever asks for it, even if films do not come by themselves; `won`: the one for
/// those who have won this mission.
pub fn of(campaign: &str, mission: &str, won: bool) -> Option<Vec<PathBuf>> {
    let place = place_of(campaign, mission, won)?;
    let files = match place {
        Place::First(game) => intro(game)?,
        Place::Table(film) => vec![path(&files::folder(GameId::S4)?, film)?],
        Place::Three(folder, name) => vec![find(GameId::S3, &names_of_3(folder, &name))?],
    };
    Some(files)
}

/// The film for somebody who has just won a mission, named as for [`before`].
pub fn after_mission(campaign: &str, mission: &str) -> Option<Vec<PathBuf>> {
    of(campaign, mission, true).filter(|_| enabled())
}

/// The film after a mission of Settlers IV that was won (`campaign` as in [`crate::campaign`],
/// the first mission is 0).
pub fn after(campaign: &str, mission: usize) -> Option<Vec<PathBuf>> {
    let film = after_win(campaign, mission).filter(|_| enabled())?;
    Some(vec![path(&files::folder(GameId::S4)?, film)?])
}

#[derive(Debug, PartialEq)]
enum Place {
    /// The film this game begins with.
    First(GameId),
    /// One of [`NAMES`].
    Table(usize),
    /// A film of Settlers III: folder and name.
    Three(&'static str, String),
}

fn place_of(campaign: &str, mission: &str, won: bool) -> Option<Place> {
    match (campaign.split_once(':')?, mission) {
        (("s4", id), n) => {
            let film = if won { after_win } else { before_mission };
            film(id, n.parse::<usize>().ok()?.checked_sub(1)?).map(Place::Table)
        }
        (("s1", "missions"), "1") if !won => Some(Place::First(GameId::S1)),
        (("s2", "roman"), "1") if !won => Some(Place::First(GameId::S2)),
        (("s3", "roman"), "1") if !won => Some(Place::First(GameId::S3)),
        (("s3", id), n) => film_of_3(id, n.parse().ok()?, won),
        _ => None,
    }
}

/// The three gods of Settlers III have a film after every second of their missions, the last one
/// after the campaign; the Amazons one before their two campaigns and three in each. (The History
/// Edition lacks that of the gods' last mission, and the Mission CD has none.)
fn film_of_3(campaign: &str, mission: usize, won: bool) -> Option<Place> {
    const AMAZONS: &str = "S3QOTA/ADD/1";
    let amazons = |n: usize| Some(Place::Three(AMAZONS, format!("DATAP0_{n}.DAT")));
    let god = match campaign {
        "asian" => 1,
        "egyptian" => 2,
        "roman" => 3,
        "amazon" | "gods" if !won => return if mission == 1 { amazons(0) } else { None },
        "amazon" | "gods" => {
            let n = [3, 8, 12].iter().position(|m| *m == mission)?;
            return amazons(n + if campaign == "gods" { 4 } else { 1 });
        }
        _ => return None,
    };
    (won && mission % 2 == 0 && (2..=8).contains(&mission)).then(|| Place::Three("S3/ADD/001", format!("02_{god:02}_{:02}.DAT", mission / 2)))
}

/// Video before campaign mission `mission` (0-based) of `campaign`.
fn before_mission(campaign: &str, mission: usize) -> Option<usize> {
    match (campaign.to_ascii_lowercase().as_str(), mission) {
        ("dark", 0) => Some(2),
        ("dark", 2) => Some(3),
        ("dark", 4) => Some(4),
        ("dark", 9) => Some(5),
        ("ao_trojan", 0) => Some(8),
        _ => None,
    }
}

/// Video after winning campaign mission `mission` of `campaign`.
fn after_win(campaign: &str, mission: usize) -> Option<usize> {
    match (campaign.to_ascii_lowercase().as_str(), mission) {
        ("dark", 11) => Some(6),
        ("ao_trojan", 4) => Some(9),
        ("ao_trojan", 11) => Some(10),
        _ => None,
    }
}

/// Whether videos are shown at all (our setting; the HE's own `Video.cfg`
/// ships with `ShowVideos=0`, so it is not consulted).
pub fn enabled() -> bool {
    crate::settings::get().show_videos && std::env::var_os("WUSEL_NO_VIDEOS").is_none()
}

/// Whether this ends a film: any key and button of any device, and a finger.
pub fn ends_it(e: &EventKind) -> bool {
    match e {
        EventKind::Key { key, down: true, repeat: false, .. } => {
            // (they go with another one that is meant for the system, as in Alt+Tab)
            use Key::*;
            !matches!(key, ShiftLeft | ShiftRight | ControlLeft | ControlRight | AltLeft | AltRight | SuperLeft | SuperRight | PrintScreen)
        }
        EventKind::Button { down, .. } | EventKind::Pad { down, .. } => *down,
        EventKind::Touch { phase, .. } => *phase == TouchPhase::Down,
        _ => false,
    }
}

/// Plays a queue of videos.
pub struct Player {
    queue: VecDeque<PathBuf>,
    cur: Option<Playing>,
    gfx: Option<Gfx>,
    /// Where the menu has the sounds of another game, which cannot play this.
    sound: Option<Box<Audio>>,
}

struct Playing {
    size: Size,
    /// In seconds.
    length: f64,
    start: Instant,
    rx: Receiver<Picture>,
    /// Next decoded picture, waiting for its time.
    next: Option<Picture>,
    /// The time of the last one.
    shown: Option<f64>,
    done: bool,
    stream: Option<u64>,
}

impl Player {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Player {
            queue: paths.into(),
            cur: None,
            gfx: None,
            sound: None,
        }
    }

    /// It is heard by itself, not through the sounds of the menu.
    pub fn with_sound(mut self) -> Self {
        // (nothing else is played with it: it needs no folder of a game)
        let folder = self.queue.front().and_then(|f| f.parent()).unwrap_or(Path::new("."));
        let mut a = Audio::new(folder, 0);
        a.set_settings(crate::settings::get().audio(a.settings));
        a.start();
        self.sound = Some(Box::new(a));
        self
    }

    pub fn has_sound(&self) -> bool {
        self.sound.is_some()
    }

    /// The next moment; `menu`: the sounds of the menu, for a film without its own. `false`: all
    /// videos are over.
    pub fn step(&mut self, menu: Option<&mut Audio>, skip: bool) -> bool {
        let mut own = self.sound.take();
        let Some(audio) = own.as_deref_mut().or(menu) else { return false };
        if skip {
            self.skip(audio);
        }
        let goes_on = self.update(audio);
        self.sound = own;
        goes_on
    }

    /// End the current video; the next queued one follows.
    pub fn skip(&mut self, audio: &mut Audio) {
        if let Some(p) = self.cur.take() {
            if let Some(id) = p.stream {
                audio.stop_stream(id);
            }
        }
    }

    /// Stop everything.
    #[allow(dead_code)]
    pub fn stop(&mut self, audio: &mut Audio) {
        self.queue.clear();
        self.skip(audio);
    }

    /// Advance; false once all videos are over.
    pub fn update(&mut self, audio: &mut Audio) -> bool {
        loop {
            if let Some(p) = self.cur.as_mut() {
                if !p.done {
                    return true;
                }
                self.skip(audio);
            }
            let Some(path) = self.queue.pop_front() else {
                return false;
            };
            match open(&path, audio) {
                Ok(p) => self.cur = Some(p),
                Err(e) => log::warn!("video {}: {e:#}", path.display()),
            }
        }
    }

    /// Draw the current picture into `view` (`w`×`h`), letterboxed.
    pub fn render(&mut self, gpu: &Gpu, format: wgpu::TextureFormat, view: &wgpu::TextureView, w: u32, h: u32) {
        let gfx = self.gfx.get_or_insert_with(|| Gfx::new(gpu, format));
        let mut have = false;
        if let Some(p) = self.cur.as_mut() {
            let now = p.start.elapsed().as_secs_f64();
            let mut latest = None;
            loop {
                if p.next.is_none() {
                    match p.rx.try_recv() {
                        Ok(pic) => p.next = Some(pic),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            // no more will come: the last one stays its time (a broken file may have
                            // ended long before)
                            p.done = now >= p.length.min(p.shown.unwrap_or(0.0) + 1.0);
                            break;
                        }
                    }
                }
                let Some(pic) = p.next.take_if(|n| n.time <= now) else { break };
                p.shown = Some(pic.time);
                latest = Some(pic);
            }
            if let Some(pic) = latest {
                gfx.upload(gpu, p.size, &pic);
            }
            have = p.shown.is_some();
        }
        gfx.draw(gpu, view, w, h, have);
    }
}

/// Debug (`WUSEL_VIDEO_SHOT=<file or table index>:<frame>` with `--shot`):
/// decode up to `frame` and draw it like the player does.
pub fn shot(gpu: &Gpu, format: wgpu::TextureFormat, spec: &str, view: &wgpu::TextureView, w: u32, h: u32) -> anyhow::Result<()> {
    let (file, frame) = spec.rsplit_once(':').unwrap_or((spec, "0"));
    if let Some(secs) = frame.strip_prefix("play") {
        // the real player for `secs` seconds (threads, timing, end)
        let dir = wusel_formats::install::find().ok_or_else(|| anyhow::anyhow!("no game data"))?;
        let mut audio = Audio::new(&dir, 0);
        let mut p = Player::new(vec![PathBuf::from(file)]);
        let t0 = Instant::now();
        let mut draws = 0;
        while p.update(&mut audio) && t0.elapsed().as_secs_f64() < secs.parse::<f64>()? {
            p.render(gpu, format, view, w, h);
            draws += 1;
            std::thread::sleep(Duration::from_millis(15));
        }
        let shown = p.cur.as_ref().and_then(|c| c.shown);
        log::info!("video: {draws} draws in {:.2?}, last frame shown {shown:?}, done {}", t0.elapsed(), p.cur.is_none());
        return Ok(());
    }
    let frame: usize = frame.parse()?;
    let path = match file.parse::<usize>() {
        Ok(i) => {
            let dir = wusel_formats::install::find().ok_or_else(|| anyhow::anyhow!("no game data"))?;
            self::path(&dir, i).ok_or_else(|| anyhow::anyhow!("video {i} not found"))?
        }
        Err(_) => PathBuf::from(file),
    };
    let mut film = Film::open(std::fs::read(&path)?)?;
    let (mut pic, mut pcm) = (None, Vec::new());
    for _ in 0..=frame {
        let Some(next) = film.next(&mut pcm)? else { break };
        pic = Some(next);
        pcm.clear();
    }
    let mut gfx = Gfx::new(gpu, format);
    if let Some(p) = &pic {
        gfx.upload(gpu, Size::of(&film), p);
    }
    gfx.draw(gpu, view, w, h, pic.is_some());
    Ok(())
}

fn open(path: &Path, audio: &mut Audio) -> anyhow::Result<Playing> {
    let mut film = Film::open(std::fs::read(path)?)?;
    let (size, length) = (Size::of(&film), film.length);
    let track = film.sound.zip(audio.device_rate());
    let (atx, arx) = sync_channel::<Vec<f32>>(64);
    let stream = track.and_then(|_| audio.play_stream(arx));
    let (tx, rx) = sync_channel::<Picture>(6);
    let name = path.display().to_string();
    std::thread::Builder::new()
        .name("video".into())
        .spawn(move || {
            let mut to_device = track.filter(|_| stream.is_some()).map(|(s, rate)| (s.channels, Resampler::new(s.rate, rate)));
            let mut pcm = Vec::new();
            loop {
                pcm.clear();
                let picture = film.next(&mut pcm);
                if let Some((channels, r)) = &mut to_device {
                    let stereo: Vec<f32> = pcm.chunks_exact(*channels).flat_map(|s| [s[0], s[s.len() - 1]]).collect();
                    let mut out = Vec::new();
                    r.process(&stereo, &mut out);
                    if !out.is_empty() && atx.send(out).is_err() {
                        to_device = None;
                    }
                }
                match picture {
                    Ok(Some(p)) if tx.send(p).is_ok() => {}
                    Ok(_) => return,
                    Err(e) => return log::warn!("video {name}: {e:#}"),
                }
            }
        })?;
    Ok(Playing { size, length, start: Instant::now() + Duration::from_millis(40), rx, next: None, shown: None, done: false, stream })
}

const SHADER: &str = r#"
@group(0) @binding(0) var ty: texture_2d<f32>;
@group(0) @binding(1) var tu: texture_2d<f32>;
@group(0) @binding(2) var tv: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: Out;
    o.pos = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    o.uv = uv;
    return o;
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

@fragment
fn fs(i: Out) -> @location(0) vec4<f32> {
    // BT.601, limited range
    let y = (textureSample(ty, samp, i.uv).r - 16.0 / 255.0) * (255.0 / 219.0);
    let u = (textureSample(tu, samp, i.uv).r - 128.0 / 255.0) * (255.0 / 224.0);
    let v = (textureSample(tv, samp, i.uv).r - 128.0 / 255.0) * (255.0 / 224.0);
    let rgb = clamp(vec3<f32>(y + 1.402 * v, y - 0.344136 * u - 0.714136 * v, y + 1.772 * u),
        vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(to_linear(rgb), 1.0);
}
"#;

/// Of the pictures, and the shape in which they are shown.
#[derive(Clone, Copy)]
struct Size {
    pixels: (u32, u32),
    shape: (u32, u32),
}

impl Size {
    fn of(film: &Film) -> Size {
        Size { pixels: (film.width as u32, film.height as u32), shape: (film.shape.0 as u32, film.shape.1 as u32) }
    }
}

struct Gfx {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// For pictures and colours of these sizes.
    tex: Option<([wgpu::Texture; 3], wgpu::BindGroup, [(u32, u32); 2])>,
    shape: (u32, u32),
}

impl Gfx {
    fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let dev = &gpu.device;
        let module = dev.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("video"),
            source: wgpu::ShaderSource::Wgsl(if format.is_srgb() {
                SHADER.into()
            } else {
                SHADER.replace("to_linear(rgb)", "rgb").into()
            }),
        });
        let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("video"),
            entries: &[
                tex_entry(0),
                tex_entry(1),
                tex_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("video"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("video"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("video"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Gfx {
            pipeline,
            layout,
            sampler,
            tex: None,
            shape: (1, 1),
        }
    }

    fn upload(&mut self, gpu: &Gpu, size: Size, pic: &Picture) {
        self.shape = size.shape;
        let ((w, h), (cw, ch)) = (size.pixels, (pic.colour.0 as u32, pic.colour.1 as u32));
        if self.tex.as_ref().is_none_or(|t| t.2 != [(w, h), (cw, ch)]) {
            let mk = |w: u32, h: u32| {
                gpu.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("video plane"),
                    size: wgpu::Extent3d {
                        width: w.max(1),
                        height: h.max(1),
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::R8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                })
            };
            let t = [mk(w, h), mk(cw, ch), mk(cw, ch)];
            let views: Vec<_> = t.iter().map(|t| t.create_view(&Default::default())).collect();
            let bg = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("video"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&views[0]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&views[1]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&views[2]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
            self.tex = Some((t, bg, [(w, h), (cw, ch)]));
        }
        let (t, _, _) = self.tex.as_ref().unwrap();
        for ((tex, data), (pw, ph)) in t.iter().zip(&pic.planes).zip([(w, h), (cw, ch), (cw, ch)]) {
            if data.len() < (pw * ph) as usize {
                continue;
            }
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pw),
                    rows_per_image: Some(ph),
                },
                wgpu::Extent3d {
                    width: pw,
                    height: ph,
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    fn draw(&self, gpu: &Gpu, view: &wgpu::TextureView, w: u32, h: u32, have: bool) {
        let mut enc = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("video") });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("video"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let (true, Some((_, bg, _))) = (have, self.tex.as_ref()) {
                let (x, y, sw, sh) = letterbox(self.shape.0, self.shape.1, w, h);
                pass.set_viewport(x, y, sw, sh, 0.0, 1.0);
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, bg, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// The largest rectangle with the video's aspect, centred in `w`×`h`.
fn letterbox(vw: u32, vh: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
    let s = (w as f32 / vw.max(1) as f32).min(h as f32 / vh.max(1) as f32);
    let (sw, sh) = (vw as f32 * s, vh as f32 * s);
    (((w as f32 - sw) / 2.0).floor(), ((h as f32 - sh) / 2.0).floor(), sw, sh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letterbox_centres() {
        assert_eq!(letterbox(640, 480, 1920, 1080), (240.0, 0.0, 1440.0, 1080.0));
        assert_eq!(letterbox(640, 480, 640, 480), (0.0, 0.0, 640.0, 480.0));
    }

    /// Every film of a campaign belongs to one of its missions, by the names that the campaigns have.
    #[test]
    fn campaign_videos() {
        let films = |of: fn(&str, usize) -> Option<usize>| -> Vec<(String, usize)> {
            let all = crate::campaign::all();
            all.iter().flat_map(|c| c.maps.iter().enumerate().filter_map(|(i, map)| Some((map.clone(), of(c.id, i)?)))).collect()
        };
        let list = |all: &[(&str, usize)]| all.iter().map(|(map, film)| (map.to_string(), *film)).collect::<Vec<_>>();
        assert_eq!(films(before_mission), list(&[("dark01", 2), ("dark03", 3), ("dark05", 4), ("dark10", 5), ("AO_trojan01", 8)]));
        assert_eq!(films(after_win), list(&[("dark12", 6), ("AO_trojan05", 9), ("AO_trojan12", 10)]));
    }

    /// The menu has other names for them.
    #[test]
    fn films_by_the_names_of_the_menu() {
        use wusel_catalog::{Language, campaigns};
        let places = |game, won| -> Vec<(String, Option<Place>)> {
            let all = campaigns::of(game, None, Language::English);
            all.iter().flat_map(|c| c.missions.iter().map(|m| (m.map.name.clone(), place_of(&c.id, &m.id, won)))).collect()
        };
        for (won, count) in [(false, 5), (true, 3)] {
            let four = places(GameId::S4, won);
            assert_eq!(four.iter().filter(|p| p.1.is_some()).count(), count);
            for (map, place) in four {
                let film = |c: &str, i| if won { after_win(c, i) } else { before_mission(c, i) };
                let known = crate::campaign::of_map(Path::new(&map)).and_then(|(c, i)| film(c.id, i));
                assert_eq!(place, known.map(Place::Table), "{map}");
            }
        }
        assert!(places(GameId::S2, true).iter().all(|p| p.1.is_none()));
        let two: Vec<_> = places(GameId::S2, false).into_iter().filter(|p| p.1.is_some()).collect();
        assert_eq!(two, [("DATA/MAPS/MISS200.WLD".to_string(), Some(Place::First(GameId::S2)))]);
        let first = places(GameId::S1, false);
        assert_eq!(first.iter().position(|p| p.1.is_some()), Some(0));
        assert_eq!(first[0].1, Some(Place::First(GameId::S1)));
        // Settlers III: the names of the maps, and those of the films
        let three = |won| -> Vec<String> {
            let name = |p: Place| match p {
                Place::Three(_, name) => name,
                p => format!("{p:?}"),
            };
            let all = places(GameId::S3, won).into_iter().filter_map(|(map, p)| Some((map.rsplit('/').next()?.to_string(), name(p?))));
            all.map(|(map, film)| format!("{} {}", map.trim_end_matches(".MAP"), film.trim_end_matches(".DAT"))).collect()
        };
        assert_eq!(three(false), ["R1 First(S3)", "Z01 DATAP0_0", "G01 DATAP0_0"]);
        let won = "R2 02_03_01, R4 02_03_02, R6 02_03_03, R8 02_03_04, E2 02_02_01, E4 02_02_02, E6 02_02_03, E8 02_02_04, \
            J2 02_01_01, J4 02_01_02, J6 02_01_03, J8 02_01_04, Z03 DATAP0_1, Z08 DATAP0_2, Z12 DATAP0_3, G03 DATAP0_4, G08 DATAP0_5, G12 DATAP0_6";
        assert_eq!(three(true).join(", "), won);
        assert_eq!([("s4:dark", "0"), ("dark", "1"), ("s4:dark", "x")].map(|(c, m)| place_of(c, m, false)), [None, None, None]);
    }

    #[test]
    fn anything_ends_a_film() {
        use wusel_input::device::{MouseButton, PadButton};
        let key = |key, down, repeat| EventKind::Key { key, ch: None, down, repeat };
        let touch = |phase| EventKind::Touch { finger: 1, phase, x: 0.0, y: 0.0 };
        let yes = [
            key(Key::Escape, true, false),
            key(Key::KeyQ, true, false),
            key(Key::BrowserBack, true, false),
            EventKind::Button { button: MouseButton::Right, down: true },
            EventKind::Pad { button: PadButton::North, down: true },
            touch(TouchPhase::Down),
        ];
        // (among them what comes after the press that started the mission)
        let no = [
            key(Key::Enter, false, false),
            key(Key::Enter, true, true),
            key(Key::AltLeft, true, false),
            EventKind::Button { button: MouseButton::Left, down: false },
            EventKind::Pad { button: PadButton::South, down: false },
            EventKind::Cursor { x: 1.0, y: 1.0, dx: 1.0, dy: 0.0 },
            touch(TouchPhase::Up),
        ];
        assert!(yes.iter().all(ends_it) && !no.iter().any(ends_it));
    }
}
