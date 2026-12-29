// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example effects -- <the game's folder> [name…]`: smoke, dust and wakes as they are in the files.

use wusel_formats_s2ng::Data;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = Data::open(std::env::args().nth(1).ok_or("which folder?")?)?;
    let names: Vec<String> = std::env::args().skip(2).collect();
    for name in data.effects().iter().filter(|n| names.is_empty() || names.contains(n)) {
        println!("{name}: {:#?}", data.effect(name)?);
    }
    Ok(())
}
