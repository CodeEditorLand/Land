//! # LibraryStore::Flow::Reducer::Run::Derive::Column_Derive: derive Column rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Column` rows, writes
//!   them and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Column rows.
pub fn Fn(Store: &Path) -> Result<String, String> {
	let Rows = crate::Projection::Column::Derive::Fn(Store)?;

	let Count = crate::Projection::Column::Write(Store, &Rows)?;

	Ok(format!("derive Column::Derive -> {Count} column(s)"))
}

use std::path::Path;
