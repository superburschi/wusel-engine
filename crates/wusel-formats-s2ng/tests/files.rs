// SPDX-License-Identifier: GPL-3.0-or-later

//! How the files are wrapped, packed and laid out.

use sha2::{Digest, Sha256};
use wusel_formats_s2ng::{Model, granny};
use wusel_model::{Alpha, Mesh};

use crate::common::data;

fn sum(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn unwraps() {
    let Some(data) = data() else { return };
    let streets = data.read("scripts/properties/streets.lua").unwrap();
    assert_eq!(streets.len(), 229);
    let sum = sum(&streets);
    assert!(sum.starts_with("a55af21c") && sum.ends_with("a0a12e24"));
}

#[test]
fn unpacks_sections() {
    let Some(data) = data() else { return };
    let sections = [
        ("map/objects/LO_LavaFog01.GR2", 2, "b44387414aea2efef768a8b3ad17f3fd6f8cdb77e82e92ebba0a7b33f1d94d9a"),
        ("buildings/MilitaryFlag1.GR2", 2, "12587081ab69534993e1699aa946a7594238e51aa2f03f00c106f36a23f1484e"),
        ("buildings/PB_N_Well01.GR2", 4, "1189490fb7c4f4fba0cfd7e0d1a9b4405f5d0896f106891f5221ded160994715"),
        ("character/animations/work_well.GR2", 0, "520bf8d3a86b5ba1a3351b94d8d3bd9624abe0a93e8deda98f2417d0c68afbce"),
        ("buildings/PB_R_Sawmill01.GR2", 0, "59d4964555ae688e3d58c1023d79013f642a6fd0d88cdc5c20421d2ff95fdff1"),
        ("buildings/PB_R_Sawmill01.GR2", 1, "c1059cce22b7b6d2d21d1815d438bba9af260c07bea289221757597cc3eec1b3"),
        ("buildings/PB_R_Sawmill01.GR2", 2, "70bae7003762850ea391a77abc656a95146c763c4ff67ac405315b3b77595047"),
        ("buildings/PB_R_Sawmill01.GR2", 3, "5701b1bcb4f068efc330cf8d1d3189ddae1f0a5b7408526d07372bff3b6f1ae6"),
        ("buildings/PB_R_Sawmill01.GR2", 4, "cb67b73bae2a7d47559503bb7dd2db34b10078413dff0b9a8a6ac86ffcf29276"),
        ("buildings/PB_R_Sawmill01.GR2", 6, "9accfad41d0bd0178c69de8ed3643e43a80ab95a3bbb5ba9e68e10ee5167a61b"),
    ];
    for (name, section, expected) in sections {
        let file = granny::File::parse(&data.read(name).unwrap()).unwrap();
        assert_eq!(sum(file.section(section).unwrap()), expected, "{name} {section}");
    }
}

#[test]
fn reads_a_house() {
    let Some(data) = data() else { return };
    let model = Model::parse(&data.read("buildings/PB_R_Sawmill01.GR2").unwrap()).unwrap();
    let ground = model.meshes.iter().find(|m| m.name == "GROUND").unwrap();
    assert_eq!((ground.vertices.len(), ground.indices.len()), (72, 32 * 3));
    let house = model.meshes.iter().find(|m| m.name == "House").unwrap();
    assert_eq!((house.vertices.len(), house.indices.len()), (4293, 2400 * 3));
    assert_eq!((house.bones.len(), model.skeletons[0].len()), (33, 25));
}

/// As the renderer takes them.
#[test]
fn looks_like_the_game() {
    let Some(data) = data() else { return };
    let kinds = |name: &str| {
        let model = data.look(name).unwrap();
        let used: Vec<_> = model.meshes.iter().flat_map(|m| &m.parts).map(|p| p.material).collect();
        assert!(used.iter().all(|m| *m < model.materials.len()), "{name}");
        let maps = model.materials.iter().flat_map(|m| [m.colour_map, m.shade_map]).flatten();
        assert!(maps.clone().all(|m| m.picture < model.pictures.len()), "{name}");
        let kinds = |m: &Mesh| m.parts.iter().map(|p| model.materials[p.material].alpha).collect::<Vec<_>>();
        let kinds: Vec<_> = model.meshes.iter().map(|m| (m.name.clone(), kinds(m))).collect();
        (kinds, model)
    };
    let (parts, model) = kinds("buildings/PB_R_Castle01.gr2");
    let marks: Vec<_> = parts.iter().filter(|(_, k)| k.contains(&Alpha::Blend)).collect();
    assert_eq!(marks, [&("GROUND".to_owned(), vec![Alpha::Blend])]);
    assert!(model.materials.iter().any(|m| m.shade_map.is_some_and(|s| s.second)));
    // Leaves have holes, and nobody's colour is that of the file, which would hide them
    let (parts, model) = kinds("map/objects/rs_treebirch01.gr2");
    assert!(parts.iter().flat_map(|(_, k)| k).any(|k| matches!(k, Alpha::Cut(_))));
    assert!(model.meshes.iter().flat_map(|m| &m.vertices).all(|v| v.colour == [255; 4]));
}

#[test]
fn reads_pictures() {
    let Some(data) = data() else { return };
    let size = |name| data.picture(name).map(|p| (p.width, p.height)).unwrap();
    assert_eq!(size("buildings/PB_R_Castle01.dds"), (512, 512));
    // By the name in the model, in another folder than the model's
    assert_eq!(data.texture("map/objects/x.gr2", "house_decal.dds"), Some("buildings/house_decal.dds".into()));
    let names = data.names();
    let pictures = names.iter().filter(|n| n.ends_with(".dds") || n.ends_with(".tga"));
    let wrong: Vec<_> = pictures.filter(|n| data.picture(n).is_err()).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// All of them, with what they hold together.
#[test]
fn reads_all_models() {
    let Some(data) = data() else { return };
    let names = data.names();
    let names: Vec<&str> = names.into_iter().filter(|n| n.ends_with(".gr2")).collect();
    let count = |names: &[&str]| {
        let mut found = [names.len(), 0, 0, 0];
        for name in names {
            let model = Model::parse(&data.read(name).unwrap());
            let model = model.unwrap_or_else(|e| panic!("{name}: {e}"));
            found[1] += model.meshes.len();
            found[2] += model.meshes.iter().map(|m| m.vertices.len()).sum::<usize>();
            found[3] += model.skeletons.iter().map(Vec::len).sum::<usize>();
        }
        found
    };
    let found = std::thread::scope(|scope| {
        let parts = names.chunks(names.len().div_ceil(8));
        let parts: Vec<_> = parts.map(|part| scope.spawn(|| count(part))).collect();
        let parts = parts.into_iter().map(|part| part.join().unwrap());
        parts.fold([0; 4], |a, b| std::array::from_fn(|i| a[i] + b[i]))
    });
    assert_eq!(found, [884, 3903, 856_538, 1207]);
}
