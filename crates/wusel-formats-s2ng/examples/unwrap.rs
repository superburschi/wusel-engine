// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example unwrap -- <the game's folder> <name from data>`: a file's contents.

use std::io::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data = wusel_formats_s2ng::Data::open(args.next().ok_or("which folder?")?)?;
    std::io::stdout().write_all(&data.read(&args.next().ok_or("which file?")?)?)?;
    Ok(())
}
