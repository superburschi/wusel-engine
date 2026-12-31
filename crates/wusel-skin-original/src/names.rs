// SPDX-License-Identifier: GPL-3.0-or-later

//! The names of the four games above our own menus: from the player's own files, but free of what lies around them there (rock,
//! a wreath, a line below), and large enough for a screen of today. They are small and hard pixels: made larger the usual way
//! they are blurred or have steps, so their contours are made steep along their own direction afterwards.

use crate::{art, i, ii, iii, iv};
use std::path::Path;
use wusel_input::draw::Image;
use wusel_match::GameId;

/// Of each pixel red, green, blue and how much of it is seen, the colours multiplied with that.
type Planes = [Vec<f32>; 4];

/// The name of this game in our menu. German has its own, all others the English one.
pub fn of(game: GameId, folder: &Path, language: &str) -> Result<Image, String> {
    let german = language == "de";
    let own = if german { "de" } else { "en" };
    let done = match game {
        GameId::S1 => larger(&closer(&first(&i::raw_name(folder, own)?), 6), 5, 0.36, 9),
        GameId::S2 => ii::logo(folder, own).map(|n| if german { n } else { orange(n) })?,
        GameId::S3 => larger(&third(&iii::raw_name(folder, german)?), 3, 0.34, 5),
        GameId::S4 => larger(&fourth(iv::raw_name(folder, german)?), 6, 0.34, 8),
        GameId::Wl => return Err("it has none of these".into()),
    };
    Ok(shadowed(&art::trimmed(&done), if game == GameId::S2 { 5.0 } else { 6.0 }))
}

fn each(i: &Image, of: impl Fn([f32; 3], usize, usize) -> [f32; 4]) -> Image {
    let w = i.w as usize;
    let one = |(n, p): (usize, &[u8])| of([p[0], p[1], p[2]].map(f32::from), n % w, n / w).map(|v| v.clamp(0.0, 255.0) as u8);
    Image { w: i.w, h: i.h, rgba: i.rgba.chunks_exact(4).enumerate().flat_map(one).collect() }
}

/// Red letters on grey rock, with a line in another colour below them.
fn first(i: &Image) -> Image {
    let red = each(i, |[r, g, b], _, _| {
        let seen = if r < g - 6.0 { 0.0 } else { ((r - b - 28.0) / 36.0).clamp(0.0, 1.0) };
        [r * 1.14 + 6.0, g * 0.98, b * 0.9, seen * 255.0]
    });
    without_small(red, 6)
}

/// A gap between two words that is much wider than others becomes a usual one, so wide.
fn closer(i: &Image, usual: usize) -> Image {
    let (w, h) = (i.w as usize, i.h as usize);
    let empty = |x: usize| (0..h).all(|y| i.rgba[(y * w + x) * 4 + 3] < 40);
    let (mut best, mut from, mut seen) = ((0, 0), None, false);
    for x in 0..w {
        match (empty(x), from) {
            (true, None) => from = Some(x),
            (false, f) => {
                if let Some(f) = f.filter(|f| seen && x - f > best.1 - best.0) {
                    best = (f, x);
                }
                (from, seen) = (None, true);
            }
            _ => {}
        }
    }
    if best.1 - best.0 <= usual {
        return i.clone();
    }
    let (left, right) = (best.0 + usual / 2, best.1 - (usual - usual / 2));
    let rgba = (0..h).flat_map(|y| [&i.rgba[y * w * 4..(y * w + left) * 4], &i.rgba[(y * w + right) * 4..(y + 1) * w * 4]].concat()).collect();
    Image { w: (w - (right - left)) as u32, h: i.h, rgba }
}

/// Only the blue numeral and the red letters over it, not the wreath, nor the words below that are blue, too.
fn third(i: &Image) -> Image {
    // (they begin at the lower end of the numeral)
    let below = i.h as usize * 213 / 280;
    let name = each(i, |[r, g, b], _, y| {
        if y >= below {
            return [0.0; 4];
        }
        let (blue, red) = (((b - r + 20.0) / 60.0).clamp(0.0, 1.0), ((r - g - 34.0) / 50.0).clamp(0.0, 1.0));
        match blue >= red {
            true => [r.min(g), g * 1.3 + 10.0, b * 1.3 + 20.0, blue * 255.0],
            false => [r, g.min(r * 0.55), b.min(r * 0.5), red * 255.0],
        }
    });
    without_small(name, 90)
}

/// Without the sign beside it that says whose mark it is.
fn fourth(mut i: Image) -> Image {
    let w = i.w as usize;
    for (n, p) in i.rgba.chunks_exact_mut(4).enumerate() {
        if n % w >= 142 && n / w < 42 {
            p[3] = 0;
        }
    }
    i
}

/// The numeral of the English name is pink, that of the German one orange as both are remembered.
fn orange(i: Image) -> Image {
    each_seen(&i, |[r, g, b]| if r > 110.0 && b > g + 12.0 { [r, r * 0.42 + g * 0.1, b * 0.08] } else { [r, g, b] })
}

fn each_seen(i: &Image, of: impl Fn([f32; 3]) -> [f32; 3]) -> Image {
    let one = |p: &[u8]| {
        let [r, g, b] = of([p[0], p[1], p[2]].map(f32::from)).map(|v| v.clamp(0.0, 255.0) as u8);
        [r, g, b, p[3]]
    };
    Image { w: i.w, h: i.h, rgba: i.rgba.chunks_exact(4).flat_map(one).collect() }
}

/// Pieces of fewer pixels than this go.
fn without_small(mut i: Image, least: usize) -> Image {
    let (w, h) = (i.w as usize, i.h as usize);
    let mut known = vec![false; w * h];
    for start in 0..w * h {
        if known[start] || i.rgba[start * 4 + 3] < 60 {
            continue;
        }
        let mut piece = vec![start];
        known[start] = true;
        let mut at = 0;
        while let Some(&p) = piece.get(at) {
            at += 1;
            let (x, y) = (p % w, p / w);
            for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                if nx < w && ny < h && !known[ny * w + nx] && i.rgba[(ny * w + nx) * 4 + 3] >= 60 {
                    known[ny * w + nx] = true;
                    piece.push(ny * w + nx);
                }
            }
        }
        if piece.len() < least {
            piece.into_iter().for_each(|p| i.rgba[p * 4 + 3] = 0);
        }
    }
    // (what is hardly there belongs to no piece)
    let near = |n: usize| {
        let (x, y) = ((n % w) as i32, (n / w) as i32);
        (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy))).any(|(x, y)| x >= 0 && y >= 0 && x < w as i32 && y < h as i32 && known[y as usize * w + x as usize] && i.rgba[(y as usize * w + x as usize) * 4 + 3] >= 60)
    };
    let lost: Vec<usize> = (0..w * h).filter(|n| (1..60).contains(&i.rgba[n * 4 + 3]) && !near(*n)).collect();
    lost.into_iter().for_each(|n| i.rgba[n * 4 + 3] = 0);
    i
}

/// So many times as large, without steps and with clear contours. `soft`: how much of a pixel is blurred before its contours
/// are made steep, `times` times.
fn larger(i: &Image, k: usize, soft: f32, times: usize) -> Image {
    const EDGE: usize = 2;
    let (sw, sh) = (i.w as usize + 2 * EDGE, i.h as usize + 2 * EDGE);
    let mut small: Planes = std::array::from_fn(|_| vec![0.0; sw * sh]);
    for (n, p) in i.rgba.chunks_exact(4).enumerate() {
        let to = (n / i.w as usize + EDGE) * sw + n % i.w as usize + EDGE;
        let seen = f32::from(p[3]) / 255.0;
        (0..3).for_each(|c| small[c][to] = f32::from(p[c]) * seen);
        small[3][to] = f32::from(p[3]);
    }
    let (w, h) = (sw * k, sh * k);
    let large = small.map(|f| blurred(&stretched(&f, (sw, sh), k), (w, h), k as f32 * soft));
    // (some of the colours that the blurring took comes back)
    let wide: Vec<Vec<f32>> = large.iter().map(|f| blurred(f, (w, h), k as f32 * 0.8)).collect();
    let mut all: Planes = std::array::from_fn(|c| match c {
        3 => large[3].clone(),
        _ => large[c].iter().zip(&wide[c]).map(|(v, w)| (v + (v - w) * 0.45).clamp(0.0, 255.0)).collect(),
    });
    for _ in 0..times {
        all = steeper(all, (w, h), k as f32);
    }
    let mut rgba = Vec::with_capacity(w * h * 4);
    for n in 0..w * h {
        let seen = all[3][n].max(1.0);
        rgba.extend([0, 1, 2].map(|c| (all[c][n] * 255.0 / seen).clamp(0.0, 255.0) as u8));
        rgba.push(((all[3][n] - 127.0) * 1.5 + 127.0).clamp(0.0, 255.0) as u8);
    }
    Image { w: w as u32, h: h as u32, rgba }
}

/// Between four pixels in each direction.
fn stretched(f: &[f32], (w, h): (usize, usize), k: usize) -> Vec<f32> {
    let part = |t: f32| match t.abs() {
        t if t < 1.0 => 1.5 * t * t * t - 2.5 * t * t + 1.0,
        t if t < 2.0 => -0.5 * t * t * t + 2.5 * t * t - 4.0 * t + 2.0,
        _ => 0.0,
    };
    let of = |n: usize, most: usize| -> [(usize, f32); 4] {
        let u = (n as f32 + 0.5) / k as f32 - 0.5;
        let from = u.floor();
        std::array::from_fn(|j| ((from as i32 + j as i32 - 1).clamp(0, most as i32 - 1) as usize, part(u - from - (j as f32 - 1.0))))
    };
    let across: Vec<_> = (0..w * k).map(|x| of(x, w)).collect();
    let mut out = Vec::with_capacity(w * h * k * k);
    for y in 0..h * k {
        let down = of(y, h);
        out.extend(across.iter().map(|xs| down.iter().map(|(y, b)| b * xs.iter().map(|(x, a)| a * f[y * w + x]).sum::<f32>()).sum::<f32>()));
    }
    out
}

fn blurred(f: &[f32], (w, h): (usize, usize), by: f32) -> Vec<f32> {
    let far = (by * 3.0).ceil() as i32;
    let part: Vec<f32> = (-far..=far).map(|d| (-(d * d) as f32 / (2.0 * by * by)).exp()).collect();
    let all: f32 = part.iter().sum();
    let mut across = vec![0.0; w * h];
    for (line, out) in f.chunks_exact(w).zip(across.chunks_exact_mut(w)) {
        for (x, o) in out.iter_mut().enumerate() {
            *o = (-far..=far).zip(&part).map(|(d, p)| p * line[(x as i32 + d).clamp(0, w as i32 - 1) as usize]).sum::<f32>() / all;
        }
    }
    let mut out = vec![0.0; w * h];
    for (y, line) in out.chunks_exact_mut(w).enumerate() {
        for (d, p) in (-far..=far).zip(&part) {
            let from = (y as i32 + d).clamp(0, h as i32 - 1) as usize * w;
            line.iter_mut().zip(&across[from..from + w]).for_each(|(o, v)| *o += v * p / all);
        }
    }
    out
}

/// One step towards contours without anything between their sides: what lies on the lighter side of one gets the lightest of
/// its neighbours, and the other way round. Which side that is follows from how the picture bends across the contour there.
fn steeper(all: Planes, (w, h): (usize, usize), k: f32) -> Planes {
    let grey: Vec<f32> = (0..w * h).map(|n| 0.35 * all[0][n] + 0.45 * all[1][n] + 0.2 * all[2][n] + 0.5 * all[3][n]).collect();
    let even = blurred(&grey, (w, h), k * 0.3);
    let at = |x: usize, y: usize| even[y.min(h - 1) * w + x.min(w - 1)];
    let mut ways = [vec![0.0; w * h], vec![0.0; w * h], vec![0.0; w * h]];
    for y in 0..h {
        for x in 0..w {
            let (gx, gy) = (at(x + 1, y) - at(x.saturating_sub(1), y), at(x, y + 1) - at(x, y.saturating_sub(1)));
            let n = y * w + x;
            (ways[0][n], ways[1][n], ways[2][n]) = (gx * gx, gx * gy, gy * gy);
        }
    }
    let [a, b, c] = ways.map(|f| blurred(&f, (w, h), k * 0.55));
    let mut side = vec![0.0f32; w * h];
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let n = y * w + x;
            let (sin, cos) = (0.5 * (2.0 * b[n]).atan2(a[n] - c[n])).sin_cos();
            let xx = even[n + 1] - 2.0 * even[n] + even[n - 1];
            let yy = even[n + w] - 2.0 * even[n] + even[n - w];
            let xy = (even[n + w + 1] - even[n + w - 1] - even[n - w + 1] + even[n - w - 1]) / 4.0;
            side[n] = (-1.2 * (cos * cos * xx + 2.0 * cos * sin * xy + sin * sin * yy)).clamp(-1.0, 1.0);
        }
    }
    all.map(|f| {
        let mut out = f.clone();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let n = y * w + x;
                let most = |a: f32, b: f32| if side[n] > 0.0 { a.max(b).max(0.0) } else { a.min(b).min(0.0) };
                let (gx, gy) = (most(f[n + 1] - f[n], f[n - 1] - f[n]), most(f[n + w] - f[n], f[n - w] - f[n]));
                out[n] = f[n] + 0.35 * side[n] * gx.hypot(gy);
            }
        }
        out
    })
}

/// With a dark line around it and a soft shadow to the lower right, so that it can be read on every ground.
fn shadowed(i: &Image, by: f32) -> Image {
    let edge = (by * 3.0).ceil() as usize;
    let (w, h) = (i.w as usize + 2 * edge, i.h as usize + 2 * edge);
    let mut seen = vec![0.0; w * h];
    for (n, p) in i.rgba.chunks_exact(4).enumerate() {
        seen[(n / i.w as usize + edge) * w + n % i.w as usize + edge] = f32::from(p[3]) / 255.0;
    }
    let (line, soft) = (blurred(&seen, (w, h), by * 0.28), blurred(&seen, (w, h), by * 0.8));
    let moved = (by * 0.6) as usize;
    let mut rgba = Vec::with_capacity(w * h * 4);
    for n in 0..w * h {
        let (x, y) = (n % w, n / w);
        let below = if x >= moved && y >= moved { soft[(y - moved) * w + x - moved] } else { 0.0 };
        let dark = (line[n] * 2.4).min(0.9).max(below * 0.75);
        let own = seen[n];
        let all = own + dark * (1.0 - own);
        let colour = match (x.checked_sub(edge), y.checked_sub(edge)) {
            (Some(x), Some(y)) if x < i.w as usize && y < i.h as usize => {
                let p = &i.rgba[(y * i.w as usize + x) * 4..];
                [p[0], p[1], p[2]].map(f32::from)
            }
            _ => [0.0; 3],
        };
        rgba.extend(colour.map(|c| (c * own / all.max(0.001)) as u8));
        rgba.push((all * 255.0) as u8);
    }
    Image { w: w as u32, h: h as u32, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> Image {
        let seen = |n: usize| (4..12).contains(&(n % 20)) && (3..9).contains(&(n / 20));
        Image { w: 20, h: 12, rgba: (0..240).flat_map(|n| if seen(n) { [200, 40, 30, 255] } else { [0; 4] }).collect() }
    }

    #[test]
    fn it_is_larger_and_its_contours_are_clear() {
        let l = larger(&block(), 5, 0.34, 6);
        assert_eq!((l.w, l.h), (24 * 5, 16 * 5));
        let at = |x: usize, y: usize| &l.rgba[(y * 120 + x) * 4..][..4];
        assert!(at(50, 40)[3] == 255 && at(50, 40)[0] > 180 && at(5, 5)[3] == 0);
        // between seen and not seen lie only few pixels
        let between = (0..120).filter(|x| (10..245).contains(&at(*x, 40)[3])).count();
        assert!(between <= 8, "{between}");
    }

    #[test]
    fn small_pieces_go_and_wide_gaps_close() {
        let mut i = block();
        i.rgba[(2 * 20 + 17) * 4 + 3] = 255;
        assert_eq!(without_small(i.clone(), 4), block());
        // (the lonely one is a word of its own here: five columns between them become two)
        assert_eq!(closer(&i, 2).w, 17);
        assert_eq!(closer(&block(), 2).w, 20);
    }

    /// For looking at them: `WUSEL_NAMES` is the folder for the pictures.
    #[test]
    fn names_of_the_games() {
        for game in [GameId::S1, GameId::S2, GameId::S3, GameId::S4] {
            let Some(folder) = wusel_match::files::folder(game) else { continue };
            for language in ["de", "en"] {
                let begun = std::time::Instant::now();
                let name = match of(game, &folder, language) {
                    Ok(name) => name,
                    // (not every edition has every language)
                    Err(e) => {
                        eprintln!("{game:?} {language}: {e}");
                        continue;
                    }
                };
                eprintln!("{game:?} {language}: {}x{} in {} ms", name.w, name.h, begun.elapsed().as_millis());
                let seen = name.rgba.chunks_exact(4).filter(|p| p[3] > 200).count() as f32 / (name.w * name.h) as f32;
                assert!(name.w > 500 && (0.1..0.9).contains(&seen), "{game:?} {language}: {}x{}, {seen}", name.w, name.h);
                if let Some(to) = std::env::var_os("WUSEL_NAMES").map(std::path::PathBuf::from) {
                    let file = std::fs::File::create(to.join(format!("{}-{language}.png", wusel_menu::world::tag(game)))).unwrap();
                    let mut e = png::Encoder::new(file, name.w, name.h);
                    e.set_color(png::ColorType::Rgba);
                    e.write_header().unwrap().write_image_data(&name.rgba).unwrap();
                }
            }
        }
    }
}
