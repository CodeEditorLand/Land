//! # LibraryStore::Flow::Reducer::Run::Reduce::Concept_Fold: fold concepts
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: folds concepts, writes them and
//!   reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Fold concepts.
pub fn Fn(Store: &Path) -> Result<String, String> {
	let Rows = crate::Knowledge::Concept::Fold::Fn(Store)?;

	let Count = crate::Knowledge::Concept::Write(Store, &Rows)?;

	Ok(format!("derive Concept::Fold -> {Count} concept(s)"))
}

use std::path::Path;
