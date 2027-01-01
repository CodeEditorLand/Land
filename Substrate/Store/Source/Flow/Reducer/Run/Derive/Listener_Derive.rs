//! # LibraryStore::Flow::Reducer::Run::Derive::Listener_Derive: derive Listener rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: derives `Listener` rows, writes
//!   them and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Derive Listener rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Rows = crate::Projection::Listener::Derive::Fn(Store)?;

	let Count = crate::Projection::Listener::Write(Store, &Rows)?;

	Ok(format!("derive Listener::Derive -> {Count} listener(s)"))
}

use std::path::Path;
