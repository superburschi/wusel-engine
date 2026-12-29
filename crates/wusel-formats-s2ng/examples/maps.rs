// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example maps -- <the game's folder> [part of a name]`: what the maps hold.

use std::collections::BTreeMap;

use wusel_formats_s2ng::map::{Map, WATER, names};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data = wusel_formats_s2ng::Data::open(args.next().ok_or("which folder?")?)?;
    let part = args.next().unwrap_or_default().to_lowercase();
    let [grounds, deposits, doodads] = ["patterns", "deposits", "doodads"]
        .map(|list| data.read(&format!("scripts/properties/{list}.lua")).map(|text| names(&text)));
    let (grounds, deposits, doodads) = (grounds?, deposits?, doodads?);
    for name in data.names().into_iter().filter(|n| n.ends_with(".s2m") && n.contains(&part)) {
        let map = match Map::parse(&data.read(name)?) {
            Ok(map) => map,
            Err(e) => {
                println!("{name}: {e}");
                continue;
            }
        };
        let (low, high) = (map.heights.iter().min().unwrap(), map.heights.iter().max().unwrap());
        let wet = map.heights.iter().filter(|h| **h < WATER).count() * 100 / map.heights.len();
        println!("{name}: {} x {}, starts {:?}, heights {low} to {high}, {wet} % water", map.width, map.height, map.starts);
        if part.is_empty() {
            continue;
        }
        let told = |numbers: Vec<u32>, names: &std::collections::HashMap<u32, String>| {
            let mut count: BTreeMap<String, u32> = BTreeMap::new();
            for n in numbers {
                *count.entry(names.get(&n).cloned().unwrap_or_else(|| format!("{n:08x}"))).or_default() += 1;
            }
            println!("    {count:?}");
        };
        told(map.patterns.clone(), &grounds);
        told(map.deposits.iter().map(|d| d.kind).collect(), &deposits);
        told(map.doodads.iter().map(|d| d.kind).collect(), &doodads);
    }
    Ok(())
}
