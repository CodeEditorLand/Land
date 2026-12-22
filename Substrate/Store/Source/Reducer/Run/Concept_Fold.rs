//! # LibraryStore::Reducer::Run::Concept_Fold: fold concepts
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: folds concepts, writes them and
//!   reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Fold concepts.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Concept::Fold(Store)?;

	let Count = crate::Concept::Write(Store, &Rows)?;

	Ok(format!("derive Concept::Fold -> {Count} concept(s)"))
}
