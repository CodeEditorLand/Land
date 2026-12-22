//! # LibraryStore::Reducer::Run::Concept_Seal: seal one concept freeze row
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: seals one concept freeze row and
//!   writes it to the `Freeze` table.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Seal one concept freeze row.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Row = crate::Concept::Seal(Store)?;

	crate::Freeze::Write(Store, &[Row])?;

	Ok(String::from("derive Concept::Seal -> 1 concept freeze"))
}
