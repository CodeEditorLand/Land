//! # LibraryStore::Flow::Reducer::Run::Seal::Freeze_Derive: derive Freeze rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Freeze` rows, writes
//!   them and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Freeze rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Build::Freeze::Derive::Fn(Store)?;

	let Count = crate::Build::Freeze::Write(Store, &Rows)?;

	Ok(format!("derive Freeze::Derive -> {Count} freeze(s)"))
}

use std::path::Path;
