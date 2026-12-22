//! # LibraryStore::Reducer::Run::Lock_Verify: verify the Lock rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: verifies the locks and reports
//!   the count read.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Verify the Lock rows.
pub fn Fn(Store:&Path) -> Result<String, String> {

	crate::Lock::Verify(Store)?;

	let Count = crate::Lock::Read(Store)?.len();

	Ok(format!("reduce Lock::Verify -> {Count} lock(s) verified"))
}
