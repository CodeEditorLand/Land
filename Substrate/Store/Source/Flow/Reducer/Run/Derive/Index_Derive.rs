//! # LibraryStore::Flow::Reducer::Run::Derive::Index_Derive: derive Index rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Index` rows, writes them
//!   and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Index rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Projection::Index::Derive::Fn(Store)?;

	let Count = crate::Projection::Index::Write(Store, &Rows)?;

	Ok(format!("derive Index::Derive -> {Count} index(es)"))
}

use std::path::Path;
