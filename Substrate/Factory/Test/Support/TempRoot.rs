//! # Factory::Test::Support::TempRoot: fresh scratch root per test
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> PathBuf`: a fresh `<temp>/FactoryExpand-<Name>-<pid>`
//!   directory, removed first when it exists and recreated empty.

use std::{
	fs,
	path::PathBuf,
};

/// A fresh scratch root keyed by process id.
pub fn Fn(Name:&str) -> PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("FactoryExpand-{Name}-{}", std::process::id()));

	let _ = fs::remove_dir_all(&Root);

	fs::create_dir_all(&Root).expect("temp root");

	Root
}
