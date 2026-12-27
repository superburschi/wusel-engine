//! The films that come with the HD graphics some players have: MP4 files with pictures in H.264 and
//! sound in AAC. Read from the player's own folder, like the pictures.

use super::{Look, Picture};
use anyhow::{Context, Result, anyhow, ensure};
use rust_h264::decoder::Frame;
use rust_h264::nal::{NalUnitType, parse_avcc, parse_avcc_config, parse_sps_info};
use rust_h264::threading::ThreadedDecoder;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::SyncSender;
use std::time::Instant;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatReader, TrackType};
use symphonia::core::io::MediaSourceStream;

/// A film, before anything of it is decoded.
pub struct Film {
    path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub look: Look,
    pub fps: f64,
    pub frames: u32,
    track: u32,
    /// How the pictures are packed, and what the decoder has to know before the first one.
    setup: Box<[u8]>,
    /// So many pictures may stand in the file before one that is seen earlier.
    mixed: usize,
}

fn reader(path: &Path) -> Result<Box<dyn FormatReader>> {
    let source = MediaSourceStream::new(Box::new(File::open(path)?), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp4");
    Ok(symphonia::default::get_probe().probe(&hint, source, Default::default(), Default::default())?)
}

/// What to do with the next picture when the clock is already at another one.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Haste {
    No,
    /// Leave out what no other picture is made from.
    Some,
    /// Go on at the next picture that stands for itself.
    Leap,
}

fn haste(next: u32, due: u32, fps: f64) -> Haste {
    match due.saturating_sub(next) as f64 / fps {
        late if late > 1.5 => Haste::Leap,
        late if late > 0.25 => Haste::Some,
        _ => Haste::No,
    }
}

impl Film {
    pub fn open(path: &Path) -> Result<Self> {
        let mut format = reader(path)?;
        let track = format.default_track(TrackType::Video).context("no pictures")?;
        let params = track.codec_params.as_ref().and_then(|c| c.video()).context("pictures of an unknown kind")?;
        let setup = params.extra_data.iter().map(|e| &e.data).find(|d| parse_avcc_config(d).is_ok());
        let setup = setup.context("no H.264")?.clone();
        let base = track.time_base.context("no clock")?;
        let whole = track.duration.context("no length")?;
        let long = base.calc_duration(whole).context("no length")?.as_secs_f64();
        let config = parse_avcc_config(&setup).map_err(anyhow::Error::msg)?;
        let of = parse_sps_info(config.sps_nals.first().context("no format")?).map_err(|e| anyhow!("{e:?}"))?;
        ensure!((of.chroma_format, of.bit_depth_luma, of.bit_depth_chroma) == (1, 8, 8), "colours in a format we do not show");
        let (width, height) = (of.width, of.height);
        ensure!(width > 0 && height > 0 && width <= 4096 && height <= 4096, "{width}×{height} points");
        // (this size stands for wide pictures, their points are 4:3)
        let shape = if (width, height) == (1440, 1080) { (1920, 1080) } else { (width, height) };
        // where the file does not say it, large pictures have the colours of large screens
        let bt709 = of.matrix == 1 || (of.matrix == 2 && height >= 720);
        // the file does not say how many there are, but how long each is seen
        let id = track.id;
        let one = loop {
            let packet = format.next_packet()?.context("empty")?;
            if packet.track_id == id {
                break packet.dur;
            }
        };
        ensure!(one.get() > 0 && long > 0.0, "empty");
        let frames = (whole.get() as f64 / one.get() as f64).round().max(1.0);
        Ok(Self {
            path: path.to_owned(),
            width,
            height,
            look: Look { shape, bt709 },
            fps: frames / long,
            frames: frames as u32,
            track: id,
            mixed: of.max_reorder_frames.unwrap_or(of.reference_frames).clamp(1, 16) as usize,
            setup,
        })
    }

    /// All pictures in their order, until nobody wants more. `start`: when the first is seen; what
    /// comes too late is left out. Without it every picture comes.
    pub fn pictures(&self, start: Option<Instant>, to: &SyncSender<Picture>) -> Result<()> {
        let mut format = reader(&self.path)?;
        let config = parse_avcc_config(&self.setup).map_err(anyhow::Error::msg)?;
        // (the game's own threads have nothing to do meanwhile)
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 6);
        let mut decoder = ThreadedDecoder::with_max_depth(threads, self.mixed);
        for nal in config.sps_nals.iter().chain(&config.pps_nals) {
            decoder.decode_nal(nal).map_err(|e| anyhow!("{e:?}"))?;
        }
        // the number of the picture that is seen next
        let mut index = 0;
        let send = |index: &mut u32, f: Frame| {
            let fits = (f.width, f.height, f.bit_depth) == (self.width, self.height, 8);
            let colour = (f.width as usize / 2, f.height as usize / 2);
            let picture = Picture { time: f64::from(*index) / self.fps, planes: [f.y, f.u, f.v], colour };
            *index += 1;
            fits && to.send(picture).is_ok()
        };
        // `gap`: something was left out since the last picture that stands for itself
        let (mut at, mut leaps, mut gap, mut left_out) = (0u32, false, false, 0u32);
        while let Some(packet) = format.next_packet()? {
            if packet.track_id != self.track {
                continue;
            }
            let nals = parse_avcc(&packet.data, config.length_size);
            let here = at;
            at += 1;
            let due = start.map_or(0, |s| (s.elapsed().as_secs_f64() * self.fps) as u32);
            let hurry = haste(here, due, self.fps);
            leaps |= hurry == Haste::Leap;
            let stands_alone = nals.iter().any(|n| n.nal_unit_type == NalUnitType::SliceIdr);
            if stands_alone && gap {
                // (nothing before this one is seen after it: from here on the count is right again)
                for f in decoder.flush() {
                    if !send(&mut index, f) {
                        return Ok(());
                    }
                }
                index = here;
                (leaps, gap) = (false, false);
            }
            let of_picture = |n: &rust_h264::nal::NalUnit| matches!(n.nal_unit_type, NalUnitType::Slice | NalUnitType::SliceIdr);
            if leaps || hurry != Haste::No && nals.iter().filter(|n| of_picture(n)).all(|n| n.nal_ref_idc == 0) {
                index += u32::from(!leaps);
                left_out += 1;
                gap = true;
                continue;
            }
            for nal in &nals {
                for f in decoder.decode_nal(nal).map_err(|e| anyhow!("{e:?}"))? {
                    if !send(&mut index, f) {
                        return Ok(());
                    }
                }
            }
        }
        for f in decoder.flush() {
            if !send(&mut index, f) {
                break;
            }
        }
        if left_out > 0 {
            log::info!("video {}: {left_out} of {at} pictures were too late", self.path.display());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hurries_only_when_late() {
        assert_eq!(haste(100, 0, 30.0), Haste::No);
        assert_eq!(haste(100, 105, 30.0), Haste::No);
        assert_eq!(haste(100, 110, 30.0), Haste::Some);
        assert_eq!(haste(100, 150, 30.0), Haste::Leap);
    }

    /// The films of the HD graphics, where they are installed: the first pictures of each,
    /// in order (with `WUSEL_DEEP=1` all of them, which takes many minutes).
    #[test]
    fn plays_the_films_of_the_hd_graphics() {
        let Some(hd) = crate::hd::folder() else { return };
        let Some(movies) = crate::audio::music::resolve_ci(&hd.root, "movies") else { return };
        let most = if std::env::var_os("WUSEL_DEEP").is_some() { u32::MAX } else { 60 };
        for folder in std::fs::read_dir(movies).unwrap().flatten() {
            for file in std::fs::read_dir(folder.path()).into_iter().flatten().flatten() {
                let film = Film::open(&file.path()).unwrap_or_else(|e| panic!("{}: {e:#}", file.path().display()));
                let started = Instant::now();
                let (tx, rx) = std::sync::mpsc::sync_channel(2);
                let (seen, light) = std::thread::scope(|s| {
                    s.spawn(|| film.pictures(None, &{ tx }).unwrap());
                    let mut light = 0u64;
                    let mut n = 0;
                    for p in rx {
                        assert_eq!((p.time * film.fps).round() as u32, n);
                        assert_eq!((p.planes[0].len(), p.planes[1].len()), ((film.width * film.height) as usize, (film.width * film.height / 4) as usize));
                        light += p.planes[0].iter().step_by(997).map(|v| u64::from(*v)).sum::<u64>();
                        n += 1;
                        if n >= most {
                            break;
                        }
                    }
                    (n, light)
                });
                let took = started.elapsed().as_secs_f64();
                println!("{}: {seen} pictures of {}×{} at {:.2}/s, {:.0}/s decoded, colours {:?}, light {light}", file.path().display(), film.width, film.height, film.fps, f64::from(seen) / took, film.look);
                assert_eq!(seen, film.frames.min(most));
            }
        }
    }
}
