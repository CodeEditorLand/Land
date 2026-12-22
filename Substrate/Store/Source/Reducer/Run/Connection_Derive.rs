//! # LibraryStore::Reducer::Run::Connection_Derive: derive Connection rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Connection` rows, writes
//!   them and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive Connection rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Connection::Derive(Store)?;

	let Count = crate::Connection::Write(Store, &Rows)?;

	Ok(format!("derive Connection::Derive -> {Count} connection(s)"))
}
