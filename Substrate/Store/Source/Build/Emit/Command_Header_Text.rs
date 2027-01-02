//! # LibraryStore::Build::Emit::Command_Header_Text: the documented header of the expanded command registry; prose lives in the sibling `Emit/Commands.md` asset

/// The documented header of the expanded command registry; prose lives in
/// the sibling `Emit/Commands.md` asset.
pub(super) const Const: &str = include_str!("Commands.md");

use super::*;
