//! # LibraryStore::Reducer::Run::Index_Derive: derive Index rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Index` rows, writes them
//!   and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive Index rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Index::Derive(Store)?;

	let Count = crate::Index::Write(Store, &Rows)?;

	Ok(format!("derive Index::Derive -> {Count} index(es)"))
}
