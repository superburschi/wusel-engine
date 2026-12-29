// SPDX-License-Identifier: GPL-3.0-or-later

//! Animals: those of the woods, and the donkeys that carry wares.

use crate::lists::{all, file, name, parse, text};
use crate::people::Doing;
use crate::{Data, Error, Result};

/// One of the woods. Its files are for [`crate::people::Skeleton`].
#[derive(Clone, Debug, PartialEq)]
pub struct Animal {
    /// `Deer`, `Rabbit`, `Elk`
    pub name: String,
    pub scale: f32,
    pub mesh: String,
    /// The file with its bones
    pub model: String,
    pub stands: String,
    pub walks: String,
    /// It falls and stays there
    pub dies: String,
}

impl Animal {
    pub fn all(data: &Data) -> Result<Vec<Animal>> {
        let list = text(data, "settings/animals.xml")?;
        let list = parse(&list)?;
        let animal = |node: roxmltree::Node| {
            let clip = |what: &str| all(node, "Animation").find(|a| name(*a).eq_ignore_ascii_case(what)).and_then(|a| file(a, "filename"));
            Some(Animal {
                name: node.tag_name().name().to_owned(),
                scale: node.attribute("scale").and_then(|s| s.trim().parse().ok()).unwrap_or(1.0),
                mesh: file(node, "mesh")?,
                model: file(node, "model")?,
                stands: clip("Stand")?,
                walks: clip("Walk")?,
                dies: clip("Dying")?,
            })
        };
        Ok(list.root_element().children().filter_map(animal).collect())
    }
}

/// The donkey that goes behind a carrier.
#[derive(Clone, Debug, PartialEq)]
pub struct Donkey {
    pub scale: f32,
    /// From fine to coarse
    pub meshes: Vec<String>,
    pub model: String,
    /// The bone that wares hang on
    pub back: String,
    /// Names as for people, with their files
    moves: Vec<(String, String)>,
    /// Wares that look different on its back
    packs: Vec<(String, String)>,
}

impl Donkey {
    pub fn read(data: &Data) -> Result<Donkey> {
        let config = text(data, "character/settler_config.xml")?;
        let config = parse(&config)?;
        let node = all(config.root(), "Donkey").next().ok_or(Error::Damaged("no donkey"))?;
        let items = text(data, "settings/items.xml")?;
        let items = parse(&items)?;
        let packs = all(items.root(), "DonkeyItems").flat_map(|d| all(d, "Item"));
        Ok(Donkey {
            scale: node.attribute("scale").and_then(|s| s.trim().parse().ok()).unwrap_or(1.0),
            meshes: ["mesh", "mesh1", "mesh2", "mesh3"].iter().filter_map(|m| file(node, m)).collect(),
            model: file(node, "model").ok_or(Error::Damaged("a donkey without bones"))?,
            back: node.attribute("link").unwrap_or(crate::people::BACK).to_owned(),
            moves: all(node, "Animation").filter_map(|a| Some((name(a), file(a, "filename")?))).collect(),
            packs: packs.filter_map(|i| Some((i.attribute("references")?.trim().to_owned(), file(i, "mesh")?))).collect(),
        })
    }

    /// The file with the movement; it goes differently under some wares.
    pub fn moves(&self, doing: Doing, holds: Option<&str>) -> Option<&str> {
        let find = |end: &str| {
            let name = format!("{}{end}", doing.name());
            self.moves.iter().find(|m| m.0.eq_ignore_ascii_case(&name)).map(|m| &m.1[..])
        };
        holds.and_then(find).or_else(|| find(""))
    }

    /// The file of a ware on its back, if it isn't the same as elsewhere.
    pub fn pack(&self, ware: &str) -> Option<&str> {
        self.packs.iter().find(|p| p.0.eq_ignore_ascii_case(ware)).map(|p| &p.1[..])
    }
}
