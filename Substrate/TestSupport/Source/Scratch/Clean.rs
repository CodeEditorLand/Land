//! # TestSupport::Scratch::Clean: best-effort scratch cleanup
//!
//! ## Contract
//!
//! - `Fn(<Path>)`: remove `<Path>` whether it is a directory or a file,
//!   ignoring an absent path and any removal error.
//!
//! ## Limits
//!
//! - Best effort only: cleanup failures never fail a test.

/// Remove a scratch directory or file, ignoring an absent path.
pub fn Fn(At: &Path) {
	match At.is_dir() {
		true => {
			let _ = std::fs::remove_dir_all(At);
		},

		false => {
			let _ = std::fs::remove_file(At);
		},
	}
}

use std::path::Path;
