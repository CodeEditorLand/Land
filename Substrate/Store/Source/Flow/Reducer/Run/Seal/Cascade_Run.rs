//! # LibraryStore::Flow::Reducer::Run::Seal::Cascade_Run: run the reducer cascade to its fixed point
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: runs `Cascade::Run::Fn`; returns
//!   the fixed-point summary when no step ran, otherwise the step list.
//!
//! ## Limits
//!
//! - Appends no `Reduction` row: the cascade's steps record their own.

/// Run the reducer cascade to its fixed point.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Steps = crate::Flow::Cascade::Run::Fn(Store)?;

	if Steps.is_empty() {
		Ok(String::from(
			"reduce Cascade::Run -> at fixed point (no new \
			 reductions)",
		))
	} else {
		Ok(format!(
			"reduce Cascade::Run -> {} step(s): {}",

			Steps.len(),

			Steps.join(", ")
		))
	}
}

use std::path::Path;
