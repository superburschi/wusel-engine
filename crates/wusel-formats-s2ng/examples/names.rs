// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example names -- <the game's folder> [part of a name]`: what files there are.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data = wusel_formats_s2ng::Data::open(args.next().ok_or("which folder?")?)?;
    let part = args.next().unwrap_or_default();
    data.names().into_iter().filter(|n| n.contains(&part)).for_each(|n| println!("{n}"));
    Ok(())
}
