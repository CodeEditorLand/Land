//! # LibraryStore::Flow::Reducer::Run::Reduce::Concept_Seal: seal one concept freeze row
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: seals one concept freeze row and
//!   writes it to the `Freeze` table.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Seal one concept freeze row.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Row = crate::Knowledge::Concept::Seal::Fn(Store)?;

	crate::Build::Freeze::Write(Store, &[Row])?;

	Ok(String::from("derive Concept::Seal -> 1 concept freeze"))
}

use std::path::Path;
