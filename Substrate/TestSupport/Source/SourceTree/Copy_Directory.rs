//! # TestSupport::SourceTree::Copy_Directory: recursively copy one source tree
//!
//! ## Contract
//!
//! - `Fn(<From>, <To>)`: creates `<To>`, walks every file under `<From>`
//!   through `SourceTree::Walk` and copies each to the same relative path under
//!   `<To>`.
//!
//! ## Limits
//!
//! - File tree only; empty source directories are not recreated.

/// Recursively copy every file under `From` to the same relative path under
/// `To`.
pub fn Fn(From: &Path, To: &Path) {
	std::fs::create_dir_all(To).expect("create copy directory");

	for Source in Walk::Fn(From, &[""], &[]) {
		let Relative = Source.strip_prefix(From).unwrap_or(&Source);

		Copy::Fn(&Source, &To.join(Relative));
	}
}

use std::path::Path;

use super::{Copy, Walk};
