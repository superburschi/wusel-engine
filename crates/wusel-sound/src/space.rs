// SPDX-License-Identifier: GPL-3.0-or-later

//! What the synthesizers send their voices through: a hall and a chorus.

use std::f32::consts::TAU;

/// Quieter than this is silent.
const SILENT: f32 = 2e-6;
const LINES: usize = 8;
/// Lengths in milliseconds that have no common echo.
const LENGTHS: [f32; LINES] = [29.7, 34.1, 39.3, 43.9, 49.1, 55.7, 61.3, 68.9];

/// A hall: eight delays that feed one another and get duller each time.
pub struct Hall {
    lines: [Vec<f32>; LINES],
    at: [usize; LINES],
    dull: [f32; LINES],
    /// How much of a line is left each time round.
    back: [f32; LINES],
    energy: f32,
}

impl Hall {
    /// `seconds` until 60 dB down.
    pub fn new(rate: f32, seconds: f32) -> Self {
        let lines = LENGTHS.map(|ms| vec![0.0; (ms / 1000.0 * rate) as usize + 1]);
        let back = LENGTHS.map(|ms| 0.001f32.powf(ms / 1000.0 / seconds));
        Self { lines, at: [0; LINES], dull: [0.0; LINES], back, energy: 0.0 }
    }

    /// Adds the answer of the hall to one channel's `input` to the stereo frames in `out`.
    pub fn render(&mut self, input: &[f32], out: &mut [f32]) {
        if self.is_silent() && input.iter().all(|x| x.abs() < SILENT) {
            return;
        }
        self.energy *= 0.5;
        for (frame, &x) in out.chunks_exact_mut(2).zip(input) {
            let mut sum = 0.0;
            for i in 0..LINES {
                self.dull[i] += 0.45 * (self.lines[i][self.at[i]] - self.dull[i]);
                sum += self.dull[i];
            }
            // (what comes out of one goes into all, turned round in a way that keeps its power)
            let all = sum * (2.0 / LINES as f32);
            for i in 0..LINES {
                self.lines[i][self.at[i]] = x + self.back[i] * (self.dull[i] - all);
                self.at[i] += 1;
                if self.at[i] == self.lines[i].len() {
                    self.at[i] = 0;
                }
            }
            let d = &self.dull;
            frame[0] += 0.5 * (d[0] - d[2] + d[4] - d[6]);
            frame[1] += 0.5 * (d[1] - d[3] + d[5] - d[7]);
            self.energy = self.energy.max(sum.abs()).max(d[0].abs()).max(x.abs());
        }
        if self.is_silent() && self.energy > 0.0 {
            self.lines.iter_mut().for_each(|l| l.fill(0.0));
            (self.dull, self.energy) = ([0.0; LINES], 0.0);
        }
    }

    pub fn is_silent(&self) -> bool {
        self.energy < SILENT
    }
}

/// Two copies, a little late and slowly out of tune, one on each side.
pub struct Chorus {
    line: Vec<f32>,
    at: usize,
    phase: f32,
    step: f32,
    rate: f32,
    energy: f32,
}

impl Chorus {
    pub fn new(rate: f32) -> Self {
        let line = vec![0.0; (0.03 * rate) as usize + 4];
        Self { line, at: 0, phase: 0.0, step: 0.4 / rate, rate, energy: 0.0 }
    }

    pub fn render(&mut self, input: &[f32], out: &mut [f32]) {
        if self.is_silent() && input.iter().all(|x| x.abs() < SILENT) {
            return;
        }
        self.energy *= 0.5;
        let n = self.line.len();
        let (sin, cos) = (TAU * self.phase).sin_cos();
        // (so slow that it does not matter within a block)
        let turn = TAU * self.step * input.len() as f32;
        let late = |wave: f32| (0.012 + 0.003 * wave) * self.rate;
        let (from, to) = ([late(sin), late(cos)], [late((TAU * self.phase + turn).sin()), late((TAU * self.phase + turn).cos())]);
        for (i, (frame, &x)) in out.chunks_exact_mut(2).zip(input).enumerate() {
            self.line[self.at] = x;
            let part = i as f32 / input.len() as f32;
            for side in 0..2 {
                let back = from[side] + (to[side] - from[side]) * part;
                let place = (self.at + n) as f32 - back;
                let (whole, rest) = (place as usize, place.fract());
                let (a, b) = (self.line[whole % n], self.line[(whole + 1) % n]);
                frame[side] += a + (b - a) * rest;
            }
            self.at = (self.at + 1) % n;
            self.energy = self.energy.max(x.abs());
        }
        self.phase = (self.phase + self.step * input.len() as f32).fract();
        if self.is_silent() {
            self.line.fill(0.0);
            self.energy = 0.0;
        }
    }

    pub fn is_silent(&self) -> bool {
        self.energy < SILENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spectrum::{peak, rms};

    const RATE: f32 = 32000.0;

    #[test]
    fn a_hall_answers_and_gets_quiet() {
        let mut h = Hall::new(RATE, 1.5);
        let mut clap = vec![0.0; 640];
        clap[0] = 1.0;
        let quiet = vec![0.0; 640];
        let mut loud = Vec::new();
        for i in 0..400 {
            let mut out = vec![0.0; 1280];
            h.render(if i == 0 { &clap } else { &quiet }, &mut out);
            assert!(peak(&out) < 1.0);
            loud.push(rms(&out));
        }
        // 20 ms a block: 60 dB down after a second and a half, or sooner as it gets duller
        assert!(loud[3] > 0.002 && loud[78] < loud[3] / 300.0, "{} {}", loud[3], loud[78]);
        assert!(h.is_silent());
    }

    #[test]
    fn a_chorus_is_as_loud_as_what_goes_in() {
        let mut c = Chorus::new(RATE);
        let tone: Vec<f32> = (0..32000).map(|i| (TAU * 440.0 * i as f32 / RATE).sin()).collect();
        let mut out = vec![0.0; 64000];
        for (x, y) in tone.chunks(64).zip(out.chunks_mut(128)) {
            c.render(x, y);
        }
        assert!((rms(&out[2000..]) - 0.707).abs() < 0.03, "{}", rms(&out[2000..]));
        // the two sides differ
        let apart: Vec<f32> = out.chunks_exact(2).map(|f| f[0] - f[1]).collect();
        assert!(rms(&apart) > 0.05);
        (0..60).for_each(|_| c.render(&[0.0; 640], &mut [0.0; 1280]));
        assert!(c.is_silent());
    }
}
