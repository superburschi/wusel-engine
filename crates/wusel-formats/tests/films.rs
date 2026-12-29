// SPDX-License-Identifier: GPL-3.0-or-later

//! The films of Settlers I to III. `WUSEL_DATA_S1`, `_S2` and `_S3` name folders of these games;
//! what is not there is left out. The numbers were taken when each picture was the same as FFmpeg's
//! to the last bit, and the sound the same but for the last ones.

use std::path::PathBuf;
use wusel_formats::film::Film;

fn file(game: &str, name: &str) -> Option<Vec<u8>> {
    let list = std::env::var_os(format!("WUSEL_DATA_{game}"))?;
    let data = std::env::split_paths(&list).find_map(|d: PathBuf| std::fs::read(d.join(name)).ok());
    if data.is_none() {
        eprintln!("skipped: no {name} in WUSEL_DATA_{game}");
    }
    data
}

/// Of the first pictures; the loudness of the sound with them.
fn look(film: &mut Film, pictures: usize) -> (usize, u64, f64) {
    let (mut n, mut h, mut pcm) = (0, 0xcbf2_9ce4_8422_2325u64, Vec::new());
    while n < pictures
        && let Some(p) = film.next(&mut pcm).unwrap()
    {
        assert_eq!(p.planes[0].len(), film.width * film.height);
        assert_eq!(p.planes[1].len(), p.colour.0 * p.colour.1);
        for &v in p.planes.iter().flatten() {
            h = (h ^ v as u64).wrapping_mul(0x100_0000_01b3);
        }
        n += 1;
    }
    let sum: f64 = pcm.iter().map(|&v| (v as f64).powi(2)).sum();
    (n, h, (sum / pcm.len().max(1) as f64).sqrt())
}

#[test]
fn pictures_and_sound() {
    // width and height, shape, rate of the sound, length in tenths of a second, checksum, loudness
    type Row = (&'static str, &'static str, [usize; 4], u32, u32, u64, f64);
    const FILMS: [Row; 7] = [
        ("S2", "VIDEO/INTRO.SMK", [320, 200, 320, 200], 22050, 1468, 0x5648_e075_8334_13f2, 0.177660),
        ("S2", "VIDEO/INTRO_GE.avi", [512, 320, 512, 320], 44100, 1469, 0xf5b0_74ca_6697_a4df, 0.129430),
        ("S3", "S3/ADD/001/EN/02_01_01.DAT", [320, 240, 320, 240], 22050, 281, 0xada8_79ff_a160_a782, 0.068742),
        // (with pictures between others and smoothed edges; with neither; with larger pictures)
        ("S1", "intro.wmv", [320, 200, 320, 200], 44100, 1238, 0x7507_b335_b127_f0c2, 0.035883),
        ("S3", "S3/ADD/001/02_01_01.DAT", [640, 480, 640, 480], 44100, 276, 0x1cd9_196a_c478_0218, 0.067336),
        ("S3", "S3/ADD/001/03_01_01.DAT", [512, 384, 512, 384], 44100, 276, 0x43cb_6751_5153_f134, 0.067825),
        ("S3", "S3QOTA/ADD/1/DATAP0_0.DAT", [512, 384, 512, 384], 44100, 1780, 0x8d06_455b_c666_cb9b, 0.019908),
    ];
    let mut wrong = Vec::new();
    for (game, name, size, rate, tenths, sum, loud) in FILMS {
        let Some(data) = file(game, name) else { continue };
        let film = Film::open(data);
        // Settlers III from GOG has its films in this kind, which nobody has written a decoder for yet.
        // (As soon as there is one, this test wants to know what they are like: a table for them, too.)
        if film.as_ref().is_err_and(|e| e.to_string().contains("\"IV50\"")) {
            eprintln!("skipped: {name} is Indeo 5, which cannot be played yet");
            continue;
        }
        let mut film = film.unwrap();
        let of = [film.width, film.height, film.shape.0, film.shape.1];
        let sound = film.sound.unwrap();
        assert_eq!(sound.channels, 2);
        let (n, h, l) = look(&mut film, 90);
        assert_eq!(n, 90, "{name}");
        let is = (of, sound.rate, (film.length * 10.0).round() as u32, h);
        if is != (size, rate, tenths, sum) || (l - loud).abs() > 1e-5 {
            wrong.push(format!("{name}: {:?}, {}, {}, {:#018x}, {l:.6}", is.0, is.1, is.2, is.3));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Whatever stands in a file: it ends, and nothing falls over.
#[test]
fn broken_files() {
    let mut seed = 7u64;
    let mut any = move |n: usize| {
        for by in [13i32, -7, 17] {
            seed ^= if by > 0 { seed << by } else { seed >> -by };
        }
        (seed >> 20) as usize % n
    };
    let names = [("S2", "VIDEO/INTRO.SMK"), ("S3", "S3/ADD/001/EN/02_01_01.DAT"), ("S1", "intro.wmv"), ("S3", "S3/ADD/001/02_01_01.DAT")];
    for data in names.into_iter().filter_map(|(game, name)| file(game, name)) {
        for round in 0..12 {
            let mut d = data[..data.len().min(300_000)].to_vec();
            let within = if round % 2 == 0 { d.len() } else { 6000 };
            for _ in 0..8 {
                let at = any(within);
                d[at] = any(256) as u8;
            }
            let Ok(mut film) = Film::open(d) else { continue };
            let mut pcm = Vec::new();
            for _ in 0..20 {
                match film.next(&mut pcm) {
                    Ok(Some(_)) => {}
                    _ => break,
                }
            }
        }
    }
    for start in [&b"BIK"[..], b"SMK2", b"RIFF", &[0x30, 0x26, 0xb2, 0x75, 0x8e, 0x66, 0xcf, 0x11, 0xa6, 0xd9, 0, 0xaa, 0, 0x62, 0xce, 0x6c]] {
        for len in [0, 20, 2000] {
            let rest = (0..len).map(|_| any(256) as u8);
            assert!(Film::open(start.iter().copied().chain(rest).collect()).is_err());
        }
    }
}
