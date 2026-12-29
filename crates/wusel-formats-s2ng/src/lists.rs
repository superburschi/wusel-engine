// SPDX-License-Identifier: GPL-3.0-or-later

//! What all of the game's lists (XML) have in common.

use roxmltree::{Document, Node};

use crate::{Data, Error, Result};

pub fn text(data: &Data, name: &str) -> Result<String> {
    Ok(String::from_utf8_lossy(&data.read(name)?).trim_start_matches('\u{feff}').to_owned())
}

pub fn parse(text: &str) -> Result<Document<'_>> {
    Document::parse(text).map_err(|_| Error::Damaged("no XML"))
}

/// All elements with this name, wherever they are.
pub fn all<'a>(of: Node<'a, 'a>, name: &'static str) -> impl Iterator<Item = Node<'a, 'a>> {
    of.descendants().filter(move |n| n.has_tag_name(name))
}

/// A file as [`Data`] wants it.
pub fn file(node: Node, name: &str) -> Option<String> {
    let path = node.attribute(name)?.replace('\\', "/").to_lowercase();
    Some(path.strip_prefix("data/").unwrap_or(&path).to_owned())
}

pub fn name(node: Node) -> String {
    node.attribute("name").unwrap_or_default().trim().to_owned()
}
