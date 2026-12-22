//! # LibraryStore::Reducer::Run::Freeze_Derive: derive Freeze rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Freeze` rows, writes
//!   them and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive Freeze rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Freeze::Derive(Store)?;

	let Count = crate::Freeze::Write(Store, &Rows)?;

	Ok(format!("derive Freeze::Derive -> {Count} freeze(s)"))
}
