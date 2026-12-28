// SPDX-License-Identifier: GPL-3.0-or-later

//! A colour for every number: first the ones people know, then as many more as somebody asks
//! for, each as far away from all before it (and from land, water and stone) as the eye allows.

use std::sync::OnceLock;

/// The first eight are those of Settlers IV, twelve more are the engine's own. Never change
/// the order: matches and presets hold the number.
pub const FIRST: [[u8; 3]; 20] = [
    [240, 21, 21],
    [69, 62, 210],
    [0, 200, 54],
    [250, 238, 0],
    [190, 75, 255],
    [253, 160, 36],
    [33, 197, 181],
    [230, 255, 255],
    [255, 128, 190],
    [146, 84, 40],
    [160, 222, 96],
    [112, 128, 144],
    [150, 200, 255],
    [128, 0, 48],
    [24, 96, 48],
    [24, 32, 112],
    [216, 188, 140],
    [128, 128, 24],
    [96, 32, 120],
    [48, 44, 48],
];

/// So many people choose from, however few play ([`too_alike`] says which are left beside those that others wear).
/// The rest is for matches with more players than that.
pub const CHOICE: usize = 64;

/// What the land looks like from above: meadow, forest, desert, water, mountain.
const LAND: [[u8; 3]; 5] = [[84, 112, 40], [44, 72, 28], [196, 168, 104], [32, 72, 128], [120, 112, 104]];

/// Colour number `n` (from 0). There is one for every player number; after that they repeat.
pub fn color(n: usize) -> [u8; 3] {
    static MORE: OnceLock<Vec<[u8; 3]>> = OnceLock::new();
    let n = n % crate::MOST;
    FIRST.get(n).copied().unwrap_or_else(|| MORE.get_or_init(more)[n - FIRST.len()])
}

/// How a colour looks, in thousandths: light and dark, green to red, blue to yellow. (Oklab, by
/// Björn Ottosson.) Rounded, so that every machine finds the same colours.
fn seen(color: [u8; 3]) -> [i32; 3] {
    seen_by(color, None)
}

/// Eyes that lack one kind of cone (for red, green or blue): what they make of red, green and
/// blue light. (G. Machado, M. Oliveira, L. Fernandes, 2009.)
const EYES: [[[f64; 3]; 3]; 3] = [
    [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
    [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
    [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
];

fn seen_by(color: [u8; 3], eyes: Option<[[f64; 3]; 3]>) -> [i32; 3] {
    let mut light = color.map(|c| {
        let c = f64::from(c) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    });
    if let Some(eyes) = eyes {
        light = eyes.map(|row| row.iter().zip(light).map(|(a, b)| a * b).sum::<f64>().clamp(0.0, 1.0));
    }
    let [r, g, b] = light;
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_994_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
    .map(|v| (v * 1000.0).round() as i32)
}

/// How different two colours look, in thousandths of the way from black to white.
fn apart(a: [i32; 3], b: [i32; 3]) -> u32 {
    let d = |i: usize| (a[i] - b[i]).pow(2) as u32;
    // (a difference of light alone is lost where the picture has shades of its own)
    (d(0) * 2 / 3 + d(1) + d(2)).isqrt()
}

fn more() -> Vec<[u8; 3]> {
    let steps = || (0..18u32).map(|i| (i * 15) as u8);
    let mut all: Vec<([u8; 3], [i32; 3], u32)> = steps()
        .flat_map(|r| steps().flat_map(move |g| steps().map(move |b| [r, g, b])))
        .map(|c| (c, seen(c)))
        // so dark that every shadow swallows them, or as white as snow
        .filter(|(_, s)| (280..=950).contains(&s[0]))
        .map(|(c, s)| (c, s, u32::MAX))
        .collect();
    let mut take = |taken: [i32; 3], weight: u32| {
        for (_, s, far) in &mut all {
            *far = (*far).min(apart(*s, taken) * weight);
        }
        all.iter().max_by_key(|(c, _, far)| (*far, std::cmp::Reverse(*c))).map(|a| (a.0, a.1))
    };
    let known = LAND.iter().map(|c| (seen(*c), 3)).chain(FIRST.iter().map(|c| (seen(*c), 2)));
    let mut next = known.fold(None, |_, (s, weight)| take(s, weight));
    let mut out = Vec::new();
    while out.len() < crate::MOST - FIRST.len()
        && let Some((color, s)) = next
    {
        out.push(color);
        next = take(s, 2);
    }
    out
}

/// Closer than this, and two colours are mixed up on a small map.
const ALIKE: u32 = 110;

/// Would people mix up these two on a small map? Nobody should choose the one while somebody wears the other.
pub fn too_alike(a: [u8; 3], b: [u8; 3]) -> bool {
    apart(seen(a), seen(b)) < ALIKE
}

/// Whom a picture in other colours helps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eyes {
    /// They see less red or less green, and mix both up.
    RedGreen,
    /// They see less blue, and mix it up with green, and yellow with grey.
    BlueYellow,
}

/// In which light a picture is drawn for them: rows for red, green and blue light, each saying how much
/// of the three goes into it. What they do not see is added to what they do see; grey stays grey.
/// (After O. Fidaner, P. Lin and N. Ozguven, 2005, with parts chosen so that the usual colours of
/// eight players are as far apart as they get.)
pub fn helped(eyes: Eyes) -> [[f32; 3]; 3] {
    let (lost, given) = match eyes {
        Eyes::RedGreen => (EYES[0], [[0.0, 0.0, 0.0], [0.7, 1.0, 0.0], [0.35, 0.0, 1.0]]),
        Eyes::BlueYellow => (EYES[2], [[1.0, 0.0, 1.0], [0.0, 1.0, 1.0], [0.0, 0.0, 0.0]]),
    };
    let one = |i: usize, j: usize| f64::from(u8::from(i == j));
    let add = |i: usize, j: usize| (0..3).map(|k| given[i][k] * (one(k, j) - lost[k][j])).sum::<f64>();
    std::array::from_fn(|i| std::array::from_fn(|j| (one(i, j) + add(i, j)) as f32))
}

/// Are there two among them that somebody would mix up on a small map? Then the colour alone
/// does not say whose something is. Counts people as well who see less red, green or blue, but
/// only what they really cannot tell apart: with the usual colours it begins at nine players.
pub fn too_similar(colors: &[[u8; 3]]) -> bool {
    let eyes = std::iter::once((None, ALIKE)).chain(EYES.into_iter().map(|e| (Some(e), 25)));
    eyes.into_iter().any(|(eyes, least)| {
        let all: Vec<_> = colors.iter().map(|c| seen_by(*c, eyes)).collect();
        all.iter().enumerate().any(|(i, a)| all[..i].iter().any(|b| apart(*a, *b) < least))
    })
}

/// What a player's colour says to whoever looks at the land.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum By {
    /// Who somebody is: the colour they chose.
    #[default]
    Player,
    /// What they are to me: blue is my own, green are allies, red is everybody else.
    Relation,
    /// The same, but every side against me has a colour of its own.
    Side,
}

/// Numbers of colours ([`color`]): blue, green and red.
const OWN: u8 = 1;
const ALLIES: u8 = 2;
const ENEMIES: u8 = 0;
/// For one side against me after the other, none like blue or green, the first ones far apart also on
/// a small soldier; then those that nobody chose a name for, and the rest last.
const SIDES: [u8; 12] = [ENEMIES, 3, 4, 7, 5, 9, 8, 13, 16, 11, 18, 19];

/// The numbers of the colours in which everybody is drawn, in the order of the players. `chosen`: what they
/// wear, `me`: whose eyes it is seen with (counted from 0; `None`: nobody who plays, who has no
/// friends and no enemies), `allied`: whether two of them are on one side now.
pub fn drawn(by: By, chosen: &[u8], me: Option<usize>, allied: impl Fn(usize, usize) -> bool) -> Vec<u8> {
    let own = |p: usize| match me {
        Some(me) if me == p => Some(OWN),
        Some(me) if allied(me, p) => Some(ALLIES),
        _ => None,
    };
    let all = 0..chosen.len();
    match (by, me) {
        (By::Player, _) | (By::Relation, None) => chosen.to_vec(),
        (By::Relation, _) => all.map(|p| own(p).unwrap_or(ENEMIES)).collect(),
        (By::Side, _) => {
            let first: &[u8] = if me.is_some() { &[] } else { &[OWN] };
            let named = 0..FIRST.len() as u8;
            let more = named.end..crate::MOST as u8;
            let rest = move |n: &u8| !SIDES.contains(n) && ![OWN, ALLIES].contains(n);
            let mut free = first.iter().copied().chain(SIDES).chain(more).chain(named.filter(rest));
            let mut out: Vec<u8> = Vec::with_capacity(chosen.len());
            for p in all {
                let known = own(p).or_else(|| (0..p).find(|q| own(*q).is_none() && allied(*q, p)).map(|q| out[q]));
                out.push(known.or_else(|| free.next()).unwrap_or(ENEMIES));
            }
            out
        }
    }
}

/// Black or white, whatever is easier to read on this colour.
pub fn ink(color: [u8; 3]) -> [u8; 3] {
    if seen(color)[0] > 640 { [0; 3] } else { [255; 3] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn a_colour_for_everybody() {
        let all: Vec<_> = (0..crate::MOST).map(color).collect();
        assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), crate::MOST, "every one only once");
        assert_eq!(all[..20], FIRST);
        // (they are part of what people know a player by: "the olive one" must not change)
        assert_eq!(all[20..24], [[195, 0, 135], [0, 150, 255], [30, 255, 255], [165, 135, 225]]);
        let closest = |n: usize| {
            let s: Vec<_> = all[..n].iter().map(|c| seen(*c)).collect();
            (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| (apart(s[i], s[j]), i, j)).min().unwrap()
        };
        assert!((2..=8).all(|n| !too_similar(&all[..n])) && (9..=250).all(|n| too_similar(&all[..n])));
        assert!(closest(CHOICE).0 >= 80, "{:?}", closest(CHOICE));
        // beside the first eight there is still a lot to choose from
        let left = (8..CHOICE).filter(|c| all[..8].iter().all(|o| !too_alike(all[*c], *o))).count();
        assert!(left >= 40 && all[..8].iter().enumerate().all(|(i, a)| all[..i].iter().all(|b| !too_alike(*a, *b))), "{left}");
        assert!(closest(250).0 >= 25, "{:?}", closest(250));
    }

    #[test]
    fn a_picture_that_helps() {
        // the closest two of the first eight, for each kind of eyes
        let closest = |colors: &[[u8; 3]], eyes| {
            let s: Vec<_> = colors.iter().map(|c| seen_by(*c, Some(eyes))).collect();
            (0..s.len()).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| apart(s[i], s[j])).min().unwrap()
        };
        let light = |c: u8| f64::from(c) / 255.0;
        let light = |c: u8| if light(c) <= 0.04045 { light(c) / 12.92 } else { ((light(c) + 0.055) / 1.055).powf(2.4) };
        let shade = |l: f64| if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
        let drawn = |eyes: Eyes, color: [u8; 3]| {
            let l = color.map(light);
            helped(eyes).map(|row| (shade(row.iter().zip(l).map(|(m, l)| f64::from(*m) * l).sum::<f64>().clamp(0.0, 1.0)) * 255.0).round() as u8)
        };
        for (eyes, kinds) in [(Eyes::RedGreen, &EYES[..2]), (Eyes::BlueYellow, &EYES[2..])] {
            let with: Vec<_> = FIRST[..8].iter().map(|c| drawn(eyes, *c)).collect();
            for kind in kinds {
                let (before, after) = (closest(&FIRST[..8], *kind), closest(&with, *kind));
                assert!(after >= 70 && after > before, "{eyes:?}: {before} {after}");
            }
            for grey in [0, 90, 255] {
                assert!(drawn(eyes, [grey; 3]).iter().all(|c| c.abs_diff(grey) <= 1), "{eyes:?} {:?}", drawn(eyes, [grey; 3]));
            }
        }
    }

    #[test]
    fn friend_and_foe() {
        // two and four against one and three, five alone
        let sides = [1, 2, 1, 2, 3];
        let allied = |a: usize, b: usize| sides[a] == sides[b];
        let chosen = [7, 6, 5, 4, 3];
        let ask = |by, me| drawn(by, &chosen, me, allied);
        assert_eq!(ask(By::Player, Some(1)), chosen);
        assert_eq!(ask(By::Relation, Some(1)), [ENEMIES, OWN, ENEMIES, ALLIES, ENEMIES]);
        assert_eq!(ask(By::Side, Some(1)), [ENEMIES, OWN, ENEMIES, ALLIES, SIDES[1]]);
        // whoever only looks on has no friends, but sees who belongs together
        assert_eq!(ask(By::Relation, None), chosen);
        assert_eq!(ask(By::Side, None), [OWN, ENEMIES, OWN, ENEMIES, SIDES[1]]);
        // a full match without sides: no two alike, and nobody like me
        let many = drawn(By::Side, &[0; crate::MOST], Some(9), |a, b| a == b);
        assert_eq!(many.iter().filter(|c| **c == OWN).count(), 1);
        assert!(many.iter().collect::<BTreeSet<_>>().len() >= crate::MOST - 1);
    }

    #[test]
    fn a_readable_number() {
        assert_eq!(ink([250, 238, 0]), [0; 3]);
        assert_eq!(ink([69, 62, 210]), [255; 3]);
    }
}
