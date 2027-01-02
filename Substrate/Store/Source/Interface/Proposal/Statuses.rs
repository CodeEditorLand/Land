//! # LibraryStore::Interface::Proposal::Statuses: the allowed proposal lifecycle statuses

/// The allowed proposal lifecycle statuses.
pub const Const: &[&str] =
	&["Proposed", "Scoped", "Decided", "Deferred", "Retired"];

use super::*;
