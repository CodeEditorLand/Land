//! # TestSupport::Scratch::Dir: fresh scratch directory per test
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <Name>) -> PathBuf`: a fresh `<temp>/<Prefix>-<Name>-<pid>`
//!   directory, removed first when it exists and recreated empty. An empty
//!   `<Name>` omits the `-<Name>` segment.
//!
//! ## Limits
//!
//! - Keyed by process id and name only; a panic leaves the directory behind.
//!   Callers may remove it with `Scratch::Clean::Fn`.

/// A fresh `<temp>/<Prefix>-<Name>-<pid>` directory, removed first and
/// recreated empty.
pub fn Fn(Prefix: &str, Name: &str) -> PathBuf {
	let Leaf = match Name.is_empty() {
		true => format!("{Prefix}-{}", std::process::id()),

		false => format!("{Prefix}-{Name}-{}", std::process::id()),
	};

	let Root = std::env::temp_dir().join(Leaf);

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	Root
}

use std::path::PathBuf;
