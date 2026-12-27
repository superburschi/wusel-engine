// SPDX-License-Identifier: GPL-3.0-or-later
//
// Ported from FFmpeg 6.1.1, https://ffmpeg.org, libavcodec/vc1dsp.c and hpeldsp.c:
// Copyright (c) 2006 Konstantin Shishkov, Copyright (c) 2000, 2001 Fabrice Bellard, Copyright (c)
// 2002-2004 Michael Niedermayer. Published there under the GNU Lesser General Public License,
// version 2.1 or later, which allows the use under this project's licence.

//! VC-1's arithmetic with pixels: transforms, places between pixels, smoothed edges.

use super::super::picture::Plane;

fn byte(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

/// Eight values from eight, for `N` columns at once.
#[inline(always)]
fn eight<const N: usize>(s: [[i32; N]; 8], round: i32) -> [[i32; N]; 8] {
    let mut to = [[0; N]; 8];
    for i in 0..N {
        let s = |k: usize| s[k][i];
        let (a, b) = (12 * (s(0) + s(4)) + round, 12 * (s(0) - s(4)) + round);
        let (c, d) = (16 * s(2) + 6 * s(6), 6 * s(2) - 16 * s(6));
        let even = [a + c, b + d, b - d, a - c];
        let odd = [
            16 * s(1) + 15 * s(3) + 9 * s(5) + 4 * s(7),
            15 * s(1) - 4 * s(3) - 16 * s(5) - 9 * s(7),
            9 * s(1) - 16 * s(3) + 4 * s(5) + 15 * s(7),
            4 * s(1) - 9 * s(3) + 15 * s(5) - 16 * s(7),
        ];
        for k in 0..4 {
            to[k][i] = even[k] + odd[k];
            to[7 - k][i] = even[k] - odd[k];
        }
    }
    to
}

#[inline(always)]
fn four<const N: usize>(s: [[i32; N]; 4], round: i32) -> [[i32; N]; 4] {
    let mut to = [[0; N]; 4];
    for i in 0..N {
        let (a, b) = (17 * (s[0][i] + s[2][i]) + round, 17 * (s[0][i] - s[2][i]) + round);
        let (c, d) = (22 * s[1][i] + 10 * s[3][i], 22 * s[3][i] - 10 * s[1][i]);
        (to[0][i], to[1][i], to[2][i], to[3][i]) = (a + c, b - d, b + d, a - c);
    }
    to
}

/// (Values are kept in 16 bits between the two steps.)
#[inline(always)]
fn turned<const W: usize, const H: usize>(s: [[i32; W]; H]) -> [[i32; H]; W] {
    let mut to = [[0; H]; W];
    for y in 0..H {
        for x in 0..W {
            to[x][y] = (s[y][x] >> 3) as i16 as i32;
        }
    }
    to
}

#[inline(always)]
fn part<const W: usize, const H: usize>(c: &[i16; 64], at: usize) -> [[i32; W]; H] {
    let mut to = [[0; W]; H];
    for (y, to) in to.iter_mut().enumerate() {
        for (x, to) in to.iter_mut().enumerate() {
            *to = c[at + 8 * y + x] as i32;
        }
    }
    to
}

/// The last step of eight rows: the lower half is rounded a little differently.
#[inline(always)]
fn low<const N: usize>(mut s: [[i32; N]; 8]) -> [[i32; N]; 8] {
    for (y, row) in s.iter_mut().enumerate() {
        for v in row {
            *v = (*v + (y > 3) as i32) >> 7;
        }
    }
    s
}

/// 8x8 values from what is said of them, columns first; in place.
pub fn whole(c: &mut [i16; 64]) {
    let s = low(eight(turned(eight(part::<8, 8>(c, 0), 4)), 64));
    for (c, v) in c.iter_mut().zip(s.as_flattened()) {
        *c = *v as i16;
    }
}

#[inline(always)]
fn add<const W: usize, const H: usize>(to: &mut Plane, x: usize, y: usize, s: [[i32; W]; H]) {
    let w = to.width;
    for (to, s) in to.data[y * w + x..].chunks_mut(w).zip(s) {
        for (to, s) in to[..W].iter_mut().zip(s) {
            *to = byte(*to as i32 + s);
        }
    }
}

/// Differences for 8x8, 8x4, 4x8 or 4x4 pixels; `one`: only the first value is not zero.
pub fn add_8x8(c: &mut [i16; 64], one: bool, to: &mut Plane, x: usize, y: usize) {
    if one {
        let v = (3 * c[0] as i32 + 1) >> 1;
        return add(to, x, y, [[(3 * v + 16) >> 5; 8]; 8]);
    }
    whole(c);
    add(to, x, y, part::<8, 8>(c, 0));
}

pub fn add_8x4(c: &[i16; 64], at: usize, one: bool, to: &mut Plane, x: usize, y: usize) {
    if one {
        let v = (3 * c[at] as i32 + 1) >> 1;
        return add(to, x, y, [[(17 * v + 64) >> 7; 8]; 4]);
    }
    // (rows first: `turned` turns before and after)
    let rows: [[i32; 8]; 4] = part(c, at);
    let mut columns = [[0; 4]; 8];
    for y in 0..4 {
        for x in 0..8 {
            columns[x][y] = rows[y][x];
        }
    }
    add(to, x, y, four(turned(eight(columns, 4)), 64).map(|r: [i32; 8]| r.map(|v| v >> 7)));
}

pub fn add_4x8(c: &[i16; 64], at: usize, one: bool, to: &mut Plane, x: usize, y: usize) {
    if one {
        let v = (17 * c[at] as i32 + 4) >> 3;
        return add(to, x, y, [[(12 * v + 64) >> 7; 4]; 8]);
    }
    let rows: [[i32; 4]; 8] = part(c, at);
    let mut columns = [[0; 8]; 4];
    for y in 0..8 {
        for x in 0..4 {
            columns[x][y] = rows[y][x];
        }
    }
    add(to, x, y, low(eight(turned(four(columns, 4)), 64)));
}

pub fn add_4x4(c: &[i16; 64], at: usize, one: bool, to: &mut Plane, x: usize, y: usize) {
    if one {
        let v = (17 * c[at] as i32 + 4) >> 3;
        return add(to, x, y, [[(17 * v + 64) >> 7; 4]; 4]);
    }
    let rows: [[i32; 4]; 4] = part(c, at);
    let mut columns = [[0; 4]; 4];
    for y in 0..4 {
        for x in 0..4 {
            columns[x][y] = rows[y][x];
        }
    }
    add(to, x, y, four(turned(four(columns, 4)), 64).map(|r: [i32; 4]| r.map(|v| v >> 7)));
}

/// 8x8 values around grey as pixels.
pub fn put(c: &[i16], stride: usize, to: &mut Plane, x: usize, y: usize) {
    let w = to.width;
    for (to, c) in to.data[y * w + x..].chunks_mut(w).zip(c.chunks(stride)).take(8) {
        for (to, c) in to[..8].iter_mut().zip(c) {
            *to = byte(*c as i32 + 128);
        }
    }
}

const TAPS: [[i32; 4]; 4] = [[0, 1, 0, 0], [-4, 53, 18, -3], [-1, 9, 9, -1], [-3, 18, 53, -4]];
const SHIFT: [i32; 4] = [0, 6, 4, 6];

/// `N` x `N` pixels at quarters of pixels; `p` begins one pixel above and left of them, `M` is `N` + 3.
#[inline]
pub fn quarters<const N: usize, const M: usize>(p: &[[u8; M]; M], x: usize, y: usize, down: bool) -> [[u8; N]; N] {
    let mut to = [[0; N]; N];
    let down = down as i32;
    let (tx, ty) = (TAPS[x], TAPS[y]);
    match (x, y) {
        (0, 0) => to.iter_mut().zip(&p[1..]).for_each(|(to, p)| to.copy_from_slice(&p[1..N + 1])),
        (_, 0) => {
            let (round, shift) = ((1 << (SHIFT[x] - 1)) - down, SHIFT[x]);
            for (to, p) in to.iter_mut().zip(&p[1..]) {
                for i in 0..N {
                    let v = tx[0] * p[i] as i32 + tx[1] * p[i + 1] as i32 + tx[2] * p[i + 2] as i32 + tx[3] * p[i + 3] as i32;
                    to[i] = byte((v + round) >> shift);
                }
            }
        }
        (0, _) => {
            let (round, shift) = ((1 << (SHIFT[y] - 1)) - 1 + down, SHIFT[y]);
            for (to, p) in to.iter_mut().zip(p.windows(4)) {
                for i in 0..N {
                    let v = ty[0] * p[0][i + 1] as i32 + ty[1] * p[1][i + 1] as i32 + ty[2] * p[2][i + 1] as i32 + ty[3] * p[3][i + 1] as i32;
                    to[i] = byte((v + round) >> shift);
                }
            }
        }
        _ => {
            let of = |i: usize| [0, 5, 1, 5][i];
            let shift = (of(x) + of(y)) >> 1;
            let round = (1 << (shift - 1)) + down - 1;
            for (to, p) in to.iter_mut().zip(p.windows(4)) {
                let mut s = [0; M];
                for i in 0..M {
                    let v = ty[0] * p[0][i] as i32 + ty[1] * p[1][i] as i32 + ty[2] * p[2][i] as i32 + ty[3] * p[3][i] as i32;
                    s[i] = (v + round) >> shift;
                }
                for i in 0..N {
                    let v = tx[0] * s[i] + tx[1] * s[i + 1] + tx[2] * s[i + 2] + tx[3] * s[i + 3];
                    to[i] = byte((v + 64 - down) >> 7);
                }
            }
        }
    }
    to
}

/// 16x16 or 8x8 pixels at halves of pixels, only from those beside them; `M` is `N` + 1.
#[inline]
pub fn halves<const N: usize, const M: usize>(p: &[[u8; M]; M], x: bool, y: bool, down: bool) -> [[u8; N]; N] {
    let mut to = [[0; N]; N];
    let round = if x && y { 2 } else { 1 } - down as u32;
    for (to, p) in to.iter_mut().zip(p.windows(2)) {
        for i in 0..N {
            let of = |x: bool, y: bool| p[y as usize][i + x as usize] as u32;
            to[i] = match (x, y) {
                (false, false) => of(false, false),
                (true, true) => (of(false, false) + of(true, false) + of(false, true) + of(true, true) + round) >> 2,
                _ => (of(false, false) + of(x, y) + round) >> 1,
            } as u8;
        }
    }
    to
}

/// 8x8 pixels of a colour at eighths of pixels.
#[inline]
pub fn eighths(p: &[[u8; 9]; 9], x: u32, y: u32, down: bool) -> [[u8; 8]; 8] {
    let mut to = [[0; 8]; 8];
    let of = [(8 - x) * (8 - y), x * (8 - y), (8 - x) * y, x * y];
    let round = if down { 28 } else { 32 };
    for (to, p) in to.iter_mut().zip(p.windows(2)) {
        for i in 0..8 {
            let v = of[0] * p[0][i] as u32 + of[1] * p[0][i + 1] as u32 + of[2] * p[1][i] as u32 + of[3] * p[1][i + 1] as u32;
            to[i] = ((v + round) >> 6) as u8;
        }
    }
    to
}

/// Halfway to what is there already.
#[inline]
pub fn mix<const N: usize>(to: &mut Plane, x: usize, y: usize, p: &[[u8; N]; N]) {
    let w = to.width;
    for (to, p) in to.data[y * w + x..].chunks_mut(w).zip(p) {
        for (to, p) in to[..N].iter_mut().zip(p) {
            *to = ((*to as u16 + *p as u16 + 1) >> 1) as u8;
        }
    }
}

/// Smooths eight places of the edge between two blocks before they become pixels: `at` is the
/// first value behind it, `over` leads across the edge, `along` along it.
pub fn smooth(s: &mut [i16], at: usize, over: usize, along: usize) {
    for i in 0..8 {
        let at = at + i * along;
        let v = [at - 2 * over, at - over, at, at + over];
        let [a, b, c, d] = v.map(|i| s[i] as i32);
        let (e, f) = (a - d, a - d + b - c);
        let (g, h) = if i & 1 == 0 { (4, 3) } else { (3, 4) };
        s[v[0]] = ((a * 8 - e + g) >> 3) as i16;
        s[v[1]] = ((b * 8 - f + h) >> 3) as i16;
        s[v[2]] = ((c * 8 + f + g) >> 3) as i16;
        s[v[3]] = ((d * 8 + e + h) >> 3) as i16;
    }
}

#[inline]
fn line(s: &mut [u8], at: usize, over: usize, q: i32) -> bool {
    // (one check for all eight places)
    let s = &mut s[at - 4 * over..][..7 * over + 1];
    let p = |i: usize| s[i * over] as i32;
    let of = |a: i32, b: i32, c: i32, d: i32| (2 * (a - d) - 5 * (b - c) + 4) >> 3;
    let mid = of(p(2), p(3), p(4), p(5));
    if mid.abs() >= q {
        return false;
    }
    let beside = of(p(0), p(1), p(2), p(3)).abs().min(of(p(4), p(5), p(6), p(7)).abs());
    let step = p(3) - p(4);
    if beside >= mid.abs() || step.abs() < 2 {
        return false;
    }
    // (always towards the other side, and at most to the middle)
    let d = (5 * (mid.abs() - beside)) >> 3;
    if (mid < 0) != (step >= 0) {
        return true;
    }
    let d = d.min(step.abs() >> 1) * step.signum();
    (s[3 * over], s[4 * over]) = (byte(p(3) - d), byte(p(4) + d));
    true
}

/// Hides an edge between blocks, `n` pixels of it: `at` is the first pixel behind it.
pub fn deblock(s: &mut [u8], at: usize, over: usize, along: usize, n: usize, q: i32) {
    for at in (0..n).step_by(4).map(|i| at + i * along) {
        // the third one decides for all four
        if line(s, at + 2 * along, over, q) {
            for i in [0, 1, 3] {
                line(s, at + i * along, over, q);
            }
        }
    }
}
