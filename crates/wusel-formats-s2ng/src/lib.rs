// SPDX-License-Identifier: GPL-3.0-or-later

//! Readers for the data files of The Settlers II 10th Anniversary ("Next Generation").
//! Nothing here ships game data or keys; everything is read from the player's own
//! installation at run time.
//!
//! ```no_run
//! use wusel_formats_s2ng::{Data, Model};
//!
//! # fn main() -> wusel_formats_s2ng::Result<()> {
//! let data = Data::open("the game's folder")?;
//! let house = Model::parse(&data.read("buildings/PB_R_Castle01.GR2")?)?;
//! for mesh in &house.meshes {
//!     println!("{}: {} vertices", mesh.name, mesh.vertices.len());
//! }
//! # Ok(())
//! # }
//! ```

pub mod animals;
pub mod data;
pub mod effects;
pub mod frames;
pub mod granny;
pub mod houses;
mod lists;
mod look;
pub mod map;
pub mod model;
pub mod motion;
pub mod oodle;
pub mod people;
pub mod picture;
pub mod ships;
pub mod stacks;
pub mod wrap;

pub use data::Data;
pub use model::Model;
pub use people::People;
pub use wrap::Key;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}: {1}")]
    Io(std::path::PathBuf, std::io::Error),
    #[error("{0} not found")]
    Missing(String),
    /// The file is not what it should be; what is wrong
    #[error("damaged file: {0}")]
    Damaged(&'static str),
    /// The files of this installation do not tell their key
    #[error("the key of the game's files was not found")]
    NoKey,
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Little endian number at `at`, `None` past the end.
pub(crate) fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}
