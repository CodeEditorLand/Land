//! # LibraryStore::Build::Emit::Command_Header_Text

use super::*;

/// The documented header of the expanded command registry; prose lives in
/// the sibling `Emit/Commands.md` asset.
pub(super) const Const:&str = include_str!("Commands.md");
