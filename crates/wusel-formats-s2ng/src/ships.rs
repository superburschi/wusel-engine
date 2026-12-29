// SPDX-License-Identifier: GPL-3.0-or-later

//! Ships of the peoples.

use crate::lists::{all, file, parse, text};
use crate::people::Tribe;
use crate::{Data, Result};

/// A ship. Its files are for [`crate::people::Skeleton::of_ship`].
#[derive(Clone, Debug, PartialEq)]
pub struct Ship {
    pub tribe: Tribe,
    pub scale: f32,
    /// While it is being built: its meshes have numbers and come one after the other
    pub frame: String,
    pub mesh: String,
    /// The file with its bones
    pub model: String,
    /// What its sails do while it lies there, and its rudder while it sails
    pub stands: String,
    pub sails: String,
}

pub struct Ships {
    pub all: Vec<Ship>,
    /// What stands on one that carries wares
    pub freight: Option<String>,
    /// And on one that looks for new land
    pub expedition: Option<String>,
}

impl Ships {
    pub fn read(data: &Data) -> Result<Ships> {
        let list = text(data, "settings/ships.xml")?;
        let list = parse(&list)?;
        let ship = |node: roxmltree::Node| {
            Some(Ship {
                tribe: Tribe::ALL.into_iter().find(|t| node.attribute("tribe").is_some_and(|n| n.trim() == t.name()))?,
                scale: node.attribute("scale").and_then(|s| s.trim().parse().ok()).unwrap_or(1.0),
                frame: file(node, "frame")?,
                mesh: file(node, "mesh")?,
                model: file(node, "model")?,
                stands: file(node, "idle")?,
                sails: file(node, "move")?,
            })
        };
        let load = |what| all(list.root(), what).find_map(|n| file(n, "mesh"));
        Ok(Ships { all: all(list.root(), "Ship").filter_map(ship).collect(), freight: load("Freight"), expedition: load("Expedition") })
    }
}
