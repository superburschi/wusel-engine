// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo run --example houses -- <the game's folder> [tribe [name]]`: what moves at each house.

use wusel_formats_s2ng::Data;
use wusel_formats_s2ng::houses::House;
use wusel_model::Clip;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data = Data::open(args.next().ok_or("which folder?")?)?;
    let (tribe, one) = (args.next(), args.next());
    for house in House::all(&data)? {
        if tribe.as_ref().is_some_and(|t| t != house.tribe.name()) || one.as_ref().is_some_and(|n| *n != house.name) {
            continue;
        }
        if !data.has(&house.mesh) {
            println!("{} {}: NO MESH {}", house.tribe.name(), house.name, house.mesh);
            continue;
        }
        let model = data.look(&house.mesh)?;
        let all: usize = model.meshes.iter().map(|m| m.indices.len() / 3).sum();
        println!("{} {}: {} meshes, {all} triangles, {} bones: {}", house.tribe.name(), house.name, model.meshes.len(), model.bones.len(),
            model.bones.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(" "));
        let working = house.working.as_ref().map(|w| &w.file);
        for (what, file) in [("open", house.open.as_ref()), ("close", house.close.as_ref()), ("work", working)] {
            let Some(file) = file else { continue };
            if !data.has(file) {
                println!("    {what}: NO FILE {file}");
                continue;
            }
            let clip = data.clip(file, &model.bones, 1.0, 10.0, false)?;
            let far = model.far(&clip);
            let count = |bone: usize| -> usize {
                model.meshes.iter().map(|m| m.indices.chunks_exact(3).filter(|t| m.skin.get(t[0] as usize).is_some_and(|h| usize::from(h.bones[0]) == bone)).count()).sum()
            };
            let told: Vec<_> = (0..far.len()).filter(|b| far[*b] > 0.01).map(|b| format!("{} {:.2} ({})", model.bones[b].name, far[b], count(b))).collect();
            let ends = [0, clip.steps()].map(|s| {
                let rest = Clip { poses: clip.pose(s).to_vec(), seconds: 0.0, ..clip.clone() };
                model.far(&rest).into_iter().fold(0.0, f32::max)
            });
            println!("    {what} {:.2} s, off at its start {:.2} and end {:.2}: {}", clip.seconds, ends[0], ends[1], told.join(", "));
        }
        for burst in house.working.iter().flat_map(|w| &w.bursts) {
            let bone = model.bone(&burst.bone);
            let at = bone.map(|b| Clip::rest(&model.bones).at(b, 0.0).point([0.0; 3]));
            println!("    {} at {} {at:.1?} from {} for {:?}", burst.effect, burst.bone, burst.from, burst.long);
        }
        if let Some(yard) = &house.yard {
            println!("    {} {} {:?}, there: {}", yard.mesh, yard.clip, yard.bones, yard.bones.iter().all(|b| model.bone(b).is_some()));
        }
    }
    Ok(())
}
