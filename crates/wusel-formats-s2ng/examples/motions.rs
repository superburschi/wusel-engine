// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example motions -- <the game's folder> [part of a name] [bones]`: what moves.

use wusel_formats_s2ng::{Data, Model, motion::Motion};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data = Data::open(args.next().ok_or("which folder?")?)?;
    let part = args.next().unwrap_or_default().to_lowercase();
    let more = args.next().is_some();
    let names = data.names();
    for name in names.into_iter().filter(|n| n.ends_with(".gr2") && n.contains(&part)) {
        let file = data.read(name)?;
        let model = Model::parse(&file)?;
        for motion in Motion::parse(&file)? {
            let groups: Vec<_> = motion.groups.iter().map(|(name, tracks)| (name, tracks.len())).collect();
            println!("{name}: {:?} {:.3} s, step {:.4}, {groups:?}", motion.name, motion.seconds, motion.step);
            if more {
                for track in motion.groups.iter().flat_map(|g| &g.1) {
                    let (p, t, s) = (&track.place, &track.turn, &track.stretch);
                    let knots = [p.knots.len(), t.knots.len(), s.knots.len()];
                    println!("    {:?}: degrees {:?}, knots {knots:?}", track.bone, [p.degree, t.degree, s.degree]);
                }
            }
        }
        for bone in model.bones().iter().filter(|_| more) {
            let at = |a: &wusel_model::Affine| a.point([0.0; 3]);
            println!("    bone {:?} in {:?}, at {:.2?}", bone.name, bone.parent, bone.unbind.inverse().map(|a| at(&a)));
        }
    }
    Ok(())
}
