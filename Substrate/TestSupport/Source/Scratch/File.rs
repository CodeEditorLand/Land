//! # TestSupport::Scratch::File: fresh scratch file path per test
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <Name>, <Extension>) -> PathBuf`: a fresh
//!   `<temp>/<Prefix>-<Name>-<pid>.<Extension>` path with any leftover file
//!   removed first. An empty `<Extension>` omits the dot.
//!
//! ## Limits
//!
//! - Returns the path only; it does not create the file. Keyed by process id
//!   and name only; a panic leaves the file behind.

/// A fresh `<temp>/<Prefix>-<Name>-<pid>.<Extension>` path with any leftover
/// file removed first.
pub fn Fn(Prefix: &str, Name: &str, Extension: &str) -> PathBuf {
	let Leaf = match Extension.is_empty() {
		true => format!("{Prefix}-{Name}-{}", std::process::id()),

		false => format!("{Prefix}-{Name}-{}.{Extension}", std::process::id()),
	};

	let At = std::env::temp_dir().join(Leaf);

	let _ = std::fs::remove_file(&At);

	At
}

use std::path::PathBuf;
