// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example paths -- <the game's folder>`: how far the people go from their place in each movement.

use wusel_formats_s2ng::{Data, motion::Motion};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = Data::open(std::env::args().nth(1).ok_or("which folder?")?)?;
    let bones = data.bones("character/models/settler_model.gr2")?;
    let find = |name: &str| bones.iter().position(|b| b.name == name).ok_or("no such bone");
    let (body, hand) = (find("Bip01 Pelvis")?, find("SLOT_HandR")?);
    let names = data.names();
    for name in names.into_iter().filter(|n| n.starts_with("character/animations/")) {
        for motion in Motion::parse(&data.read(name)?)? {
            let clip = motion.clip(&bones, 1.0, 10.0, false);
            let ends = |bone: usize| {
                let places = (0..=clip.steps()).map(|s| clip.pose(s)[bone].point([0.0; 3]));
                places.fold([[f32::MAX; 3], [f32::MIN; 3]], |[l, h], p| {
                    [std::array::from_fn(|i| l[i].min(p[i])), std::array::from_fn(|i| h[i].max(p[i]))]
                })
            };
            let [low, high] = ends(body);
            let far = low.iter().chain(&high).enumerate().filter(|(i, _)| i % 3 != 1).map(|(_, x)| x.abs()).fold(0.0, f32::max);
            println!("{far:5.2} {:6.2} s  body {low:.2?} {high:.2?}  hand {:.2?}  {name}", clip.seconds, ends(hand));
        }
    }
    Ok(())
}
