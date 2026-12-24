//! # LibraryStore::Flow::Reducer::Run_Lifecycle

/// Run every reducer registered with one lifecycle (`Init`, `Connected`,
/// `Disconnected`, `Upgrade`) in one transaction, under the anonymous
/// context. Returns `(Reducer.ID, output)` per ran reducer.
pub fn Fn(
	Store:&Path,

	Which:&str,
) -> Result<Vec<(String, String)>, String> {
	Run_Lifecycle_With::Fn(Store, Which, "", "")
}

use super::*;
