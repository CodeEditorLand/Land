//! # LibraryStore::Flow::Reducer::With_Lifecycle: the reducers registered with one lifecycle (`Init`, `Connected`, `Disconnected`, `Upgrade`)

/// The reducers registered with one lifecycle (`Init`, `Connected`,
/// `Disconnected`, `Upgrade`).
pub fn Fn(Store: &Path, Which: &str) -> Result<Vec<Type>, String> {
	Ok(Read(Store)?
		.into_iter()
		.filter(|Each| Each.Lifecycle == Which)
		.collect())
}

use super::*;
