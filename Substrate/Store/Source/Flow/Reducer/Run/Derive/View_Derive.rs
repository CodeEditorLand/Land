//! # LibraryStore::Flow::Reducer::Run::Derive::View_Derive: derive View rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `View` rows, writes them
//!   and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive View rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Projection::View::Derive::Fn(Store)?;

	let Count = crate::Projection::View::Write(Store, &Rows)?;

	Ok(format!("derive View::Derive -> {Count} view(s)"))
}

use std::path::Path;
