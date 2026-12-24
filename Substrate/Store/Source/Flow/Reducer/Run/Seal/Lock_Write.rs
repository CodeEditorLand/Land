//! # LibraryStore::Flow::Reducer::Run::Seal::Lock_Write: seal and write the Lock rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: seals the lock rows, writes them
//!   and reports the count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Seal and write the Lock rows.
pub fn Fn(Store:&Path) -> Result<String, String> {
	let Rows = crate::Build::Lock::Seal::Fn(Store)?;

	let Count = crate::Build::Lock::Write(Store, &Rows)?;

	Ok(format!("derive Lock::Write -> {Count} lock(s)"))
}
