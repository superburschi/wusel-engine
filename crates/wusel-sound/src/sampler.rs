// SPDX-License-Identifier: GPL-3.0-or-later

//! Plays the instruments of a SoundFont ([`crate::soundfont`]): recordings with envelopes,
//! slow oscillators, a filter that dulls soft notes, and a hall and a chorus for all.

use crate::midi::{Channel, DRUMS, Event};
use crate::soundfont::{DRUM_BANK, Font, Region, Sample, generator as g};
use crate::space::{Chorus, Hall};
use std::collections::HashMap;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
use std::sync::Arc;

const MOST_VOICES: usize = 96;
/// Loudness of everything, so that full pieces stay below the limiter and are as loud as
/// those of the other synthesizers.
const GAIN: f32 = 0.5;
/// Frames between two looks at envelopes and oscillators.
const CONTROL: usize = 64;
/// Quieter than this (in centibels) is silent.
const SILENT: f32 = 960.0;
/// Seconds until 60 dB down, in the hall.
const HALL: f32 = 1.7;
/// The hardware that fonts are made for takes only this part of what is written there.
const ATTENUATION: f32 = 0.4;
/// A voice that has to go is gone after this many seconds.
const QUICK: f32 = 0.012;

/// Seconds, from timecents.
fn seconds(cents: f32) -> f32 {
    if cents <= -11_900.0 { 0.0 } else { 2f32.powf(cents.min(8000.0) / 1200.0) }
}

/// From hundredths of a semitone above 8.176 Hz.
fn hertz(cents: f32) -> f32 {
    8.176 * 2f32.powf(cents / 1200.0)
}

/// Factor from centibels of attenuation.
fn factor(centibels: f32) -> f32 {
    10f32.powf(-centibels / 200.0)
}

/// Rises, stays, sinks to a level and, when the key is up, to nothing. 0 to 1.
#[derive(Debug, Clone, Copy)]
struct Envelope {
    delay: f32,
    attack: f32,
    hold: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    time: f32,
    level: f32,
    released: bool,
}

impl Envelope {
    /// From the eight generators; `sustain` is what is left of the whole.
    fn new(v: &[f32], key: f32, sustain: f32) -> Self {
        let by_key = |time: f32, scale: f32| seconds(time + (60.0 - key) * scale);
        let (delay, attack) = (seconds(v[0]), seconds(v[1]));
        Self {
            delay,
            attack,
            hold: by_key(v[2], v[6]),
            decay: by_key(v[3], v[7]),
            sustain: sustain.clamp(0.0, 1.0),
            release: seconds(v[5]),
            time: 0.0,
            level: if delay + attack > 0.0 { 0.0 } else { 1.0 },
            released: false,
        }
    }

    fn step(&mut self, by: f32) {
        self.time += by;
        if self.released {
            self.level = (self.level - by / self.release.max(QUICK)).max(0.0);
            return;
        }
        let t = self.time - self.delay;
        let after = t - self.attack - self.hold;
        self.level = if t <= 0.0 {
            0.0
        } else if t < self.attack {
            t / self.attack
        } else if after <= 0.0 {
            1.0
        } else {
            (1.0 - after / self.decay.max(0.001)).max(self.sustain)
        };
    }

    fn is_rising(&self) -> bool {
        !self.released && self.time < self.delay + self.attack
    }
}

/// A slow triangle, -1 to 1, that begins after a while.
#[derive(Debug, Clone, Copy)]
struct Swing {
    delay: f32,
    hz: f32,
}

impl Swing {
    fn at(&self, time: f32) -> f32 {
        let turn = ((time - self.delay).max(0.0) * self.hz + 0.25).fract();
        1.0 - 4.0 * (turn - 0.5).abs()
    }
}

/// Lets low tones through, and a little more of those at its edge.
#[derive(Clone, Copy, Default)]
struct Low {
    a: [f32; 3],
    gain: f32,
    state: [f32; 2],
}

impl Low {
    fn tune(&mut self, hz: f32, resonance: f32, rate: f32) {
        let w = (PI * hz.clamp(20.0, 0.45 * rate) / rate).tan();
        // (0 centibels are the flattest filter)
        let q = FRAC_1_SQRT_2 * 10f32.powf(resonance.clamp(0.0, 960.0) / 200.0);
        let a = 1.0 / (1.0 + w * (w + 1.0 / q));
        self.a = [a, w * a, w * w * a];
        self.gain = (FRAC_1_SQRT_2 / q).sqrt();
    }

    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let [a, b, c] = self.a;
        let v = x * self.gain - self.state[1];
        let band = a * self.state[0] + b * v;
        let low = self.state[1] + b * self.state[0] + c * v;
        self.state = [2.0 * band - self.state[0], 2.0 * low - self.state[1]];
        low
    }
}

/// How loud it is on both sides, in the hall and in the chorus.
type Levels = [f32; 4];

struct Voice {
    channel: u8,
    note: u8,
    /// Same for all that began with the same key.
    stroke: u64,
    class: i32,
    held: bool,
    sample: Arc<Sample>,
    at: f64,
    end: f64,
    /// First frame of the part that repeats, and its length; 0 if none does.
    repeat: [usize; 2],
    /// Repeats only while the key is down.
    until_release: bool,
    /// Frames of the recording per frame, without bend and oscillators.
    speed: f64,
    /// Attenuation in centibels.
    quiet: f32,
    pan: f32,
    sends: [f32; 2],
    volume: Envelope,
    shape: Envelope,
    swing: Swing,
    vibrato: Swing,
    /// Cents for the pitch from the swing, the vibrato and the second envelope;
    pitch: [f32; 3],
    /// for the filter from the swing and the envelope; centibels from the swing.
    dull: [f32; 2],
    tremolo: f32,
    /// Cents, and centibels of resonance; none if it lets everything through.
    filter: Option<[f32; 2]>,
    low: Low,
    levels: Option<Levels>,
    over: bool,
}

/// What a voice shares with the others.
struct Out<'a> {
    dry: &'a mut [f32],
    hall: &'a mut [f32],
    chorus: &'a mut [f32],
}

impl Voice {
    fn new(region: &Region, sample: Arc<Sample>, note: u8, velocity: u8, rate: f32) -> Self {
        let mut v = region.values.map(|x| x as f32);
        v[g::ATTENUATION] *= ATTENUATION;
        let fixed = |what: usize, played: u8| match region.values[what] {
            n @ 0..=127 => n as u8,
            _ => played,
        };
        let (key, velocity) = (fixed(g::KEY, note), fixed(g::VELOCITY, velocity));
        for m in &region.modulators {
            v[m.to as usize] += m.value(key, velocity);
        }
        let place = |fine: usize, coarse: usize| {
            region.values[fine] as i64 + 32768 * region.values[coarse] as i64
        };
        let frames = sample.data.len() as i64;
        let start = place(g::START, g::START_COARSE).clamp(0, frames - 1);
        let end = (frames + place(g::END, g::END_COARSE)).clamp(start + 1, frames);
        let from = sample.repeat[0] as i64 + place(g::LOOP_START, g::LOOP_START_COARSE);
        let to = sample.repeat[1] as i64 + place(g::LOOP_END, g::LOOP_END_COARSE);
        let (from, to) = (from.clamp(0, end), to.clamp(0, end));
        let mode = region.values[g::MODE] & 3;
        let repeats = mode & 1 == 1 && to - from >= 8;
        let root = match region.values[g::ROOT] {
            n @ 0..=127 => n as f32,
            _ => sample.root as f32,
        };
        let k = key as f32;
        let cents = (k - root) * v[g::SCALE]
            + 100.0 * v[g::COARSE_TUNE]
            + v[g::FINE_TUNE]
            + sample.correction as f32;
        let swing = |delay: usize, hz: usize| Swing { delay: seconds(v[delay]), hz: hertz(v[hz]).min(100.0) };
        let sustain = 1.0 - v[g::VOL_ENV + 4].max(0.0) / 1000.0;
        let filters = v[g::FILTER] < 13_400.0 || v[g::MOD_ENV_TO_FILTER] < 0.0 || v[g::RESONANCE] > 10.0;
        Self {
            channel: 0,
            note,
            stroke: 0,
            class: region.values[g::CLASS],
            held: false,
            at: start as f64,
            end: end as f64,
            repeat: if repeats { [from as usize, (to - from) as usize] } else { [0; 2] },
            until_release: mode == 3,
            speed: 2f64.powf(cents as f64 / 1200.0) * sample.rate as f64 / rate as f64,
            sample,
            quiet: v[g::ATTENUATION].clamp(0.0, 1440.0),
            pan: v[g::PAN] / 1000.0,
            sends: [g::REVERB, g::CHORUS].map(|s| (v[s] / 1000.0).clamp(0.0, 1.0)),
            volume: Envelope::new(&v[g::VOL_ENV..g::VOL_ENV + 8], k, sustain),
            shape: Envelope::new(&v[g::MOD_ENV..g::MOD_ENV + 8], k, 1.0 - v[g::MOD_ENV + 4] / 1000.0),
            swing: swing(g::MOD_LFO_DELAY, g::MOD_LFO_FREQ),
            vibrato: swing(g::VIB_LFO_DELAY, g::VIB_LFO_FREQ),
            pitch: [v[g::MOD_LFO_TO_PITCH], v[g::VIB_LFO_TO_PITCH], v[g::MOD_ENV_TO_PITCH]],
            dull: [v[g::MOD_LFO_TO_FILTER], v[g::MOD_ENV_TO_FILTER]],
            tremolo: v[g::MOD_LFO_TO_VOLUME],
            filter: filters.then_some([v[g::FILTER], v[g::RESONANCE]]),
            low: Low::default(),
            levels: None,
            over: false,
        }
    }

    /// The volume envelope: straight up, but what sinks does so in decibels.
    fn loudness(&self) -> f32 {
        let level = self.volume.level;
        if level <= 0.0 {
            0.0
        } else if self.volume.is_rising() {
            level
        } else {
            factor((1.0 - level) * 1000.0)
        }
    }

    fn release(&mut self) {
        self.held = false;
        if !self.volume.released {
            // from as loud as it is just now
            let now = self.loudness();
            self.volume.level = if now > 0.0 { (1.0 + now.log10() / 5.0).max(0.0) } else { 0.0 };
            self.volume.released = true;
            self.shape.released = true;
        }
    }

    /// Makes room for another one.
    fn stop(&mut self) {
        self.release();
        self.volume.release = 5.0 * QUICK;
    }

    /// At most [`CONTROL`] frames.
    fn render(&mut self, out: &mut Out, c: &Channel, rate: f32) {
        let frames = out.hall.len();
        let time = self.volume.time;
        let (swing, vibrato) = (self.swing.at(time), self.vibrato.at(time));
        // where the envelopes are at the end of these frames
        let before = self.loudness();
        self.volume.step(frames as f32 / rate);
        self.shape.step(frames as f32 / rate);
        let shape = self.shape.level;
        let quiet = self.quiet + swing * self.tremolo;
        let level = |v: u8| (v as f32 / 127.0).powi(2);
        let gain = GAIN * level(c.volume) * level(c.expression) * factor(quiet);
        let side = (c.side() + self.pan).clamp(0.0, 1.0);
        let (right, left) = (side * FRAC_PI_2).sin_cos();
        // full up is a fifth, as the description says
        let send = |own: f32, channel: u8| (own + 0.2 * channel as f32 / 127.0).min(1.0);
        let shares = [left, right, send(self.sends[0], c.reverb), send(self.sends[1], c.chorus)];
        let to: Levels = shares.map(|s| s * gain * self.loudness());
        let from = self.levels.unwrap_or(shares.map(|s| s * gain * before));
        self.levels = Some(to);

        let cents = swing * self.pitch[0] + vibrato * self.pitch[1] + shape * self.pitch[2];
        let step = self.speed * 2f64.powf((cents / 1200.0 + c.bend / 12.0) as f64);
        if let Some([cutoff, resonance]) = self.filter {
            let cents = cutoff + swing * self.dull[0] + shape * self.dull[1];
            self.low.tune(hertz(cents.clamp(1500.0, 13_500.0)), resonance, rate);
        }

        let data = &self.sample.data[..self.end as usize];
        let [first, length] = self.repeat;
        let repeats = length > 0 && !(self.until_release && self.volume.released);
        let last = first + length;
        let look = |i: usize| -> f32 {
            let i = if repeats && i >= last { first + (i - last) % length } else { i };
            data.get(i).copied().unwrap_or(0) as f32
        };
        let part = 1.0 / frames as f32;
        for i in 0..frames {
            if repeats {
                while self.at >= last as f64 {
                    self.at -= length as f64;
                }
            } else if self.at >= self.end {
                self.over = true;
                break;
            }
            let whole = self.at as usize;
            let t = (self.at - whole as f64) as f32;
            let before = if whole > 0 { data[whole - 1] as f32 } else { 0.0 };
            let [p, q, r, s] = match data.get(whole..whole + 3) {
                Some(d) if !repeats || whole + 3 <= last => [before, d[0] as f32, d[1] as f32, d[2] as f32],
                _ => [before, look(whole), look(whole + 1), look(whole + 2)],
            };
            // a curve through the four points around it
            let x = q + 0.5 * t * (r - p + t * (2.0 * p - 5.0 * q + 4.0 * r - s + t * (3.0 * (q - r) + s - p)));
            let mut x = x / 32768.0;
            if self.filter.is_some() {
                x = self.low.next(x);
            }
            let now = i as f32 * part;
            let share = |n: usize| x * (from[n] + (to[n] - from[n]) * now);
            out.dry[2 * i] += share(0);
            out.dry[2 * i + 1] += share(1);
            out.hall[i] += share(2);
            out.chorus[i] += share(3);
            self.at += step;
        }
        let sunk = !self.volume.is_rising() && time > self.volume.delay + self.volume.attack;
        let gone = self.volume.level <= 0.0 || self.quiet + (1.0 - self.volume.level) * 1000.0 > SILENT;
        self.over |= (sunk || self.volume.released) && gone;
    }
}

pub struct Synth {
    rate: f32,
    font: Arc<Font>,
    channels: [Channel; 16],
    voices: Vec<Voice>,
    strokes: u64,
    /// What this piece has needed so far; none for those that cannot be read.
    samples: HashMap<u16, Option<Arc<Sample>>>,
    hall: Hall,
    chorus: Chorus,
    sends: [Vec<f32>; 2],
    /// Frames since the last look at the envelopes began.
    phase: usize,
}

impl Synth {
    pub fn new(font: Arc<Font>, rate: u32) -> Self {
        let rate = rate.max(1000) as f32;
        Self {
            rate,
            font,
            channels: [Channel::default(); 16],
            voices: Vec::new(),
            strokes: 0,
            samples: HashMap::new(),
            hall: Hall::new(rate, HALL),
            chorus: Chorus::new(rate),
            sends: Default::default(),
            phase: 0,
        }
    }

    pub fn event(&mut self, e: Event) {
        match e {
            Event::On { channel, note, velocity } => self.on(channel & 15, note & 127, velocity & 127),
            Event::Off { channel, note } => {
                let pedal = self.channels[channel as usize & 15].pedal;
                let is_it = |v: &&mut Voice| {
                    (v.channel, v.note) == (channel, note) && !v.volume.released && !v.held
                };
                // the oldest stroke of this key
                let first = self.voices.iter_mut().filter(is_it).map(|v| v.stroke).min();
                for v in self.voices.iter_mut().filter(|v| Some(v.stroke) == first) {
                    if pedal { v.held = true } else { v.release() }
                }
            }
            Event::Program { channel, program } => {
                self.channels[channel as usize & 15].program = program;
            }
            Event::Control { channel, number, value } => {
                let c = &mut self.channels[channel as usize & 15];
                c.control(number, value);
                let pedal = c.pedal;
                for v in self.voices.iter_mut().filter(|v| v.channel == channel) {
                    match number {
                        120 => v.stop(),
                        123 => v.release(),
                        _ if v.held && !pedal => v.release(),
                        _ => {}
                    }
                }
            }
            Event::Bend { channel, value } => {
                self.channels[channel as usize & 15].bend = value as f32 / 4096.0;
            }
        }
    }

    fn on(&mut self, channel: u8, note: u8, velocity: u8) {
        let font = self.font.clone();
        let (bank, program) =
            if channel == DRUMS { (DRUM_BANK, 0) } else { (0, self.channels[channel as usize].program) };
        let Some(preset) = font.preset(bank, program) else { return };
        self.strokes += 1;
        for region in preset.plays(note, velocity) {
            let read = || match font.sample(region.sample) {
                Ok(s) => Some(s),
                Err(e) => {
                    log::warn!("{}: {e}", preset.name);
                    None
                }
            };
            let Some(sample) = self.samples.entry(region.sample).or_insert_with(read).clone() else { continue };
            let mut voice = Voice::new(region, sample, note, velocity, self.rate);
            (voice.channel, voice.stroke) = (channel, self.strokes);
            if voice.class > 0 {
                // an open cymbal ends when it is closed
                let same = |v: &&mut Voice| {
                    (v.channel, v.class) == (channel, voice.class) && v.stroke != voice.stroke
                };
                self.voices.iter_mut().filter(same).for_each(Voice::stop);
            }
            if self.voices.len() >= MOST_VOICES {
                // the oldest one that is fading already, else the oldest
                let i = self.voices.iter().position(|v| v.volume.released).unwrap_or(0);
                self.voices.remove(i);
            }
            self.voices.push(voice);
        }
    }

    /// Adds stereo frames to `out`.
    pub fn render(&mut self, mut out: &mut [f32]) {
        while !out.is_empty() {
            let n = (CONTROL - self.phase).min(out.len() / 2);
            if n == 0 {
                return;
            }
            let (now, rest) = std::mem::take(&mut out).split_at_mut(2 * n);
            self.sends.iter_mut().for_each(|s| {
                s.clear();
                s.resize(n, 0.0);
            });
            let [hall, chorus] = &mut self.sends;
            for v in &mut self.voices {
                let c = &self.channels[v.channel as usize & 15];
                v.render(&mut Out { dry: now, hall, chorus }, c, self.rate);
            }
            self.voices.retain(|v| !v.over);
            self.hall.render(hall, now);
            self.chorus.render(chorus, now);
            self.phase = (self.phase + n) % CONTROL;
            out = rest;
        }
    }

    pub fn is_silent(&self) -> bool {
        self.voices.is_empty() && self.hall.is_silent() && self.chorus.is_silent()
    }

    /// Bytes of the recordings in memory.
    pub fn memory(&self) -> usize {
        self.samples.values().flatten().map(|s| 2 * s.data.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::soundfont::tests::{made, sine};
    use crate::spectrum::{level_at, loudest_near, peak, rms};

    const RATE: u32 = 32000;

    fn synth(generators: &[(usize, i32)]) -> Synth {
        let bytes: &'static [u8] = Box::leak(made(&sine(), generators).into_boxed_slice());
        let mut s = Synth::new(Arc::new(Font::built(bytes).unwrap()), RATE);
        // (no hall)
        s.event(Event::Control { channel: 0, number: 91, value: 0 });
        s
    }

    fn on(note: u8, velocity: u8) -> Event {
        Event::On { channel: 0, note, velocity }
    }

    /// The left side of so many seconds.
    fn left(s: &mut Synth, seconds: f32) -> Vec<f32> {
        let mut out = vec![0.0; (seconds * RATE as f32) as usize * 2];
        // blocks of any length
        out.chunks_mut(2 * 777).for_each(|b| s.render(b));
        out.iter().step_by(2).copied().collect()
    }

    #[test]
    fn notes_have_their_pitch_and_go_on() {
        for (note, hz) in [(69, 440.0), (57, 220.0), (81, 880.0), (72, 523.25)] {
            let mut s = synth(&[(g::MODE, 1)]);
            s.event(on(note, 100));
            let x = left(&mut s, 2.0);
            let heard = loudest_near(&x[32000..48000], RATE as f32, hz);
            assert!((heard / hz - 1.0).abs() < 0.002, "{heard} instead of {hz}");
            assert!((rms(&x[8000..16000]) / rms(&x[48000..56000]) - 1.0).abs() < 0.05);
            // nothing beside it: the repeated part has no seam
            assert!(level_at(&x[32000..48000], RATE as f32, hz * 1.37) < 0.01 * peak(&x));
        }
    }

    #[test]
    fn a_wheel_bends_and_a_key_ends() {
        let mut s = synth(&[(g::MODE, 1), (g::VOL_ENV + 5, -1200)]);
        s.event(on(69, 100));
        s.event(Event::Bend { channel: 0, value: 8191 });
        let x = left(&mut s, 1.0);
        let heard = loudest_near(&x[8000..24000], RATE as f32, 493.9);
        assert!((heard / 493.9 - 1.0).abs() < 0.002, "{heard}");
        s.event(Event::Off { channel: 0, note: 69 });
        assert!(peak(&left(&mut s, 0.1)) > 0.001);
        left(&mut s, 0.6);
        assert!(s.voices.is_empty());
        left(&mut s, 4.0);
        assert!(s.is_silent());
    }

    #[test]
    fn the_pedal_holds() {
        let mut s = synth(&[(g::MODE, 1)]);
        let pedal = |value| Event::Control { channel: 0, number: 64, value };
        s.event(pedal(127));
        s.event(on(60, 90));
        s.event(Event::Off { channel: 0, note: 60 });
        assert!(rms(&left(&mut s, 0.5)[8000..]) > 0.005);
        s.event(pedal(0));
        left(&mut s, 0.3);
        assert!(s.voices.is_empty());
    }

    #[test]
    fn harder_is_louder() {
        let loud = |velocity| {
            let mut s = synth(&[(g::MODE, 1)]);
            s.event(on(60, velocity));
            rms(&left(&mut s, 0.5))
        };
        let part = loud(64) / loud(127);
        assert!((part - 0.254).abs() < 0.02, "{part}");
    }

    #[test]
    fn a_filter_dulls() {
        let loud = |cutoff| {
            let mut s = synth(&[(g::MODE, 1), (g::FILTER, cutoff)]);
            s.event(on(81, 100));
            rms(&left(&mut s, 0.5)[8000..])
        };
        // 220 Hz: two octaves below the tone, 24 dB
        let part = loud(5700) / loud(13500);
        assert!((0.04..0.09).contains(&part), "{part}");
    }

    #[test]
    fn a_recording_without_repeats_ends() {
        let mut s = synth(&[]);
        s.event(on(69, 100));
        left(&mut s, 1.2);
        assert!(s.voices.is_empty());
    }

    #[test]
    fn envelopes() {
        // rises for half a second, sinks by 20 dB
        let mut s = synth(&[(g::MODE, 1), (g::VOL_ENV + 1, -1200), (g::VOL_ENV + 3, -1200), (g::VOL_ENV + 4, 200)]);
        s.event(on(69, 100));
        let x = left(&mut s, 1.5);
        let part = |from: usize| rms(&x[from..from + 1600]);
        assert!((part(7200) / part(14400) - 0.5).abs() < 0.05);
        assert!((part(40000) / part(15200) - 0.1).abs() < 0.03, "{}", part(40000) / part(15200));
    }

    #[test]
    fn one_of_a_class_ends_the_other() {
        let mut s = synth(&[(g::MODE, 1), (g::CLASS, 3)]);
        s.event(on(60, 100));
        left(&mut s, 0.2);
        s.event(on(64, 100));
        left(&mut s, 0.2);
        assert_eq!(s.voices.iter().map(|v| v.note).collect::<Vec<_>>(), [64]);
    }

    #[test]
    fn crowds_do_not_grow() {
        let mut s = synth(&[(g::MODE, 1)]);
        (0..100).for_each(|n| s.event(on(20 + n, 127)));
        assert_eq!(s.voices.len(), MOST_VOICES);
        assert!(left(&mut s, 0.5).iter().all(|x| x.is_finite()));
    }
}
