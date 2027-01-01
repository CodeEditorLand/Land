//! # LibraryStore::Flow::Reducer::Run::Seal::Lock_Verify: verify the Lock rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: verifies the locks and reports
//!   the count read.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Verify the Lock rows.
pub fn Fn(Store: &Path) -> Result<String, String> {
	crate::Build::Lock::Verify::Fn(Store)?;

	let Count = crate::Build::Lock::Read(Store)?.len();

	Ok(format!("reduce Lock::Verify -> {Count} lock(s) verified"))
}

use std::path::Path;
