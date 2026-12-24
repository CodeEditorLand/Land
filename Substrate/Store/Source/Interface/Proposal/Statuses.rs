//! # LibraryStore::Interface::Proposal::Statuses

use super::*;

/// The allowed proposal lifecycle statuses.
pub const Const:&[&str] =
	&["Proposed", "Scoped", "Decided", "Deferred", "Retired"];
