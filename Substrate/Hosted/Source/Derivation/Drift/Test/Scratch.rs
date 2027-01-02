//! # Hosted::Derivation::Drift::Test::Scratch: create one named scratch root under the OS temp directory

/// Create one named scratch root under the OS temp directory, removing any
/// previous directory of the same name.
pub(super) fn Fn(Name: &str) -> PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("hosted-drift-{}-{Name}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("create scratch root");

	Root
}

use std::path::PathBuf;
