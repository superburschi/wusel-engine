// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example colours -- <the game's folder> [part of a name]`: which vertex colours models have.

use std::collections::BTreeMap;

use wusel_formats_s2ng::{Data, Model};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data = Data::open(args.next().ok_or("which folder?")?)?;
    let part = args.next().unwrap_or_default().to_lowercase();
    for name in data.names().into_iter().filter(|n| n.ends_with(".gr2") && n.contains(&part)) {
        for mesh in Model::parse(&data.read(name)?)?.meshes {
            let mut colours = BTreeMap::new();
            for v in &mesh.vertices {
                *colours.entry(v.colour.map(|c| (c * 20.0) as i32 * 5)).or_insert(0) += 1;
            }
            let few: Vec<_> = colours.iter().take(4).collect();
            println!("{name} {}: {} colours, {few:?}", mesh.name, colours.len());
        }
    }
    Ok(())
}
