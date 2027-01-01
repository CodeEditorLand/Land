//! # LibraryStore::Flow::Reducer::Run::Derive::Connection_Derive: derive Connection rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Connection` rows, writes
//!   them and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Connection rows.
pub fn Fn(Store: &Path) -> Result<String, String> {
	let Rows = crate::Flow::Connection::Derive::Fn(Store)?;

	let Count = crate::Flow::Connection::Write(Store, &Rows)?;

	Ok(format!("derive Connection::Derive -> {Count} connection(s)"))
}

use std::path::Path;
