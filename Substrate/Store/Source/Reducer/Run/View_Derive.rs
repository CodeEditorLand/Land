//! # LibraryStore::Reducer::Run::View_Derive: derive View rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `View` rows, writes them
//!   and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive View rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::View::Derive(Store)?;

	let Count = crate::View::Write(Store, &Rows)?;

	Ok(format!("derive View::Derive -> {Count} view(s)"))
}
