//! # LibraryStore::Build::Emit::Route_Header_Text

use super::*;

/// The documented header of the route registration; prose lives in the
/// sibling `Emit/Routes.md` asset.
pub(super) const Const:&str = include_str!("Routes.md");
