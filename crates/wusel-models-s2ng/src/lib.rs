// SPDX-License-Identifier: GPL-3.0-or-later

//! The Settlers II 10th Anniversary for `wusel-view-3d`: its models as a set of theirs, and its maps.
//! Everything is read from the player's own copy; [`Painted`] adds houses that it lacks, with its pictures on them.

mod magic;
pub mod map;
mod painted;
mod tenth;

pub use painted::Painted;
pub use tenth::Tenth;
