// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example pictures -- <the game's folder> [part of a name]`: size, mean colour,
//! how far from grey, and how much is clear.

use wusel_formats_s2ng::Data;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data = Data::open(args.next().ok_or("which folder?")?)?;
    let part = args.next().unwrap_or_default().to_lowercase();
    for name in data.names().into_iter().filter(|n| n.contains(&part)) {
        let Ok(p) = data.picture(name) else { continue };
        let count = (p.width * p.height) as f32;
        let mean = |i: usize| p.rgba.chunks_exact(4).map(|p| f32::from(p[i])).sum::<f32>() / count;
        let grey = |p: &[u8]| f32::from(p[0].abs_diff(p[1]).max(p[1].abs_diff(p[2])));
        let far = p.rgba.chunks_exact(4).map(grey).sum::<f32>() / count;
        let clear = p.rgba.chunks_exact(4).filter(|p| p[3] < 128).count() as f32 / count;
        let mean = [0, 1, 2, 3].map(mean);
        println!("{name}: {}×{}, {mean:.0?}, {far:.0} from grey, {clear:.2} clear", p.width, p.height);
    }
    Ok(())
}
