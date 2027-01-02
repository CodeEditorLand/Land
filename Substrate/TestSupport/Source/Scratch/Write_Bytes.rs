//! # TestSupport::Scratch::Write_Bytes: write one binary fixture file under a scratch root
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Relative>, <Bytes>) -> PathBuf`: creates
//!   `<Root>/<Relative>`'s parent directories as needed, writes `<Bytes>`, and
//!   returns the path.
//!
//! ## Limits
//!
//! - Panics on an I/O failure; the caller removes the root.

/// Write `<Bytes>` to `<Root>/<Relative>`, creating parents as needed, and
/// return the path.
pub fn Fn(Root: &Path, Relative: &str, Bytes: &[u8]) -> PathBuf {
	let At = Root.join(Relative);

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent).expect("create fixture directory");
	}

	std::fs::write(&At, Bytes).expect("write fixture file");

	At
}

use std::path::{Path, PathBuf};
