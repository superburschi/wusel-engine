// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example models -- <the game's folder> [part of a name]`: what the models hold.

use wusel_formats_s2ng::{Data, Model, granny};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data = Data::open(args.next().ok_or("which folder?")?)?;
    let part = args.next().unwrap_or_default().to_lowercase();
    let names = data.names();
    for name in names.into_iter().filter(|n| n.ends_with(".gr2") && n.contains(&part)) {
        let file = data.read(name)?;
        let raw = granny::File::parse(&file)?;
        let root = raw.root();
        let skeletons = root.objects("Skeletons");
        let bones: Vec<usize> = skeletons.iter().map(|s| s.objects("Bones").len()).collect();
        let info = root.object("ArtToolInfo");
        let units = info.and_then(|i| i.number("UnitsPerMeter"));
        let model = Model::parse(&file)?;
        println!("{name}: {units:?} units, bones {bones:?}, box {:.1?}", model.bounds());
        println!("    axes {:?}", model.axes());
        for mesh in &model.meshes {
            let (v, t) = (mesh.vertices.len(), mesh.indices.len() / 3);
            println!("    {}: {v} vertices, {t} triangles, {} bones", mesh.name, mesh.bones.len());
            for group in &mesh.groups {
                let m = &group.material;
                println!("        {} × {:?}, {:?}", group.triangles, m.texture, m.light_map);
            }
        }
    }
    Ok(())
}
