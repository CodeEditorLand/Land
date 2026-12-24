//! # LibraryStore::Build::Emit::Terminal_Header_Text

use super::*;

/// The documented header of the terminal registry; prose lives in the sibling
/// `Emit/Terminals.md` asset.
pub(super) const Const:&str = include_str!("Terminals.md");
