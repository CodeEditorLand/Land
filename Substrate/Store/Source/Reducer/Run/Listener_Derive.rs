//! # LibraryStore::Reducer::Run::Listener_Derive: derive Listener rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Listener` rows, writes
//!   them and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive Listener rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Listener::Derive(Store)?;

	let Count = crate::Listener::Write(Store, &Rows)?;

	Ok(format!("derive Listener::Derive -> {Count} listener(s)"))
}
