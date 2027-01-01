//! # LibraryStore::Flow::Connection::Of_Kind

/// The outgoing edges of one reducer of one kind (`Compose`, `After`,
/// `Before`), ordered by `Order` then `ID`.
pub fn Fn(
	Store: &std::path::Path,

	From: &str,

	Kind: &str,
) -> Result<Vec<Type>, String> {
	Ok(Edges::Fn(Store, From)?
		.into_iter()
		.filter(|Each| Each.Kind == Kind)
		.collect())
}

use super::*;
