//! # LibraryStore::Flow::Connection::Edges: the outgoing edges of one reducer, ordered by `Order` then `ID`

/// The outgoing edges of one reducer, ordered by `Order` then `ID`.
pub fn Fn(Store: &std::path::Path, From: &str) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.From == From,
		|Each| (Each.Order, Each.ID.clone()),
	))
}

use super::*;
