//! # LibraryStore::Reducer::Run::Column_Derive: derive Column rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Column` rows, writes
//!   them and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive Column rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Column::Derive(Store)?;

	let Count = crate::Column::Write(Store, &Rows)?;

	Ok(format!("derive Column::Derive -> {Count} column(s)"))
}
