//! # Hosted::Test::Support::Root: fresh scratch directory per test
//!
//! ## Contract
//!
//! - `Fn(<Prefix>) -> PathBuf`: a fresh `<temp>/<Prefix>-<pid>` directory,
//!   removed first when it exists and recreated empty.
//!
//! ## Limits
//!
//! - Keyed only by process id; tests in one process use distinct prefixes. A
//!   panic leaves the directory behind; the caller removes it.

/// A fresh `<temp>/<Prefix>-<pid>` directory, removed first and recreated
/// empty.
pub fn Fn(Prefix:&str) -> PathBuf {

	let Root =
		std::env::temp_dir().join(format!("{Prefix}-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch root");

	Root
}

use std::path::PathBuf;
