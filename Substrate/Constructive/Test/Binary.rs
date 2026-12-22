//! # Constructive::Test::Binary: target binary resolution order
//!
//! ## Contract
//!
//! - `Binary::Fn(<Name>, <Root>, <Release>) -> String` MUST prefer
//!   `Target/debug/<Name>` for a debug build and `Target/release/<Name>` for a
//!   release build.
//! - When the preferred directory lacks the binary, `Fn` MUST fall back to the
//!   other target directory.
//! - When neither directory holds the binary, `Fn` MUST return the bare
//!   `<Name>` so the caller resolves it from `PATH`.
//! - A binary found under `<Root>` MUST be returned as an absolute path.
//! - A target binary named with the platform executable suffix
//!   (`std::env::consts::EXE_SUFFIX`) MUST also be found.
//!
//! ## Limits
//!
//! - Uses a temporary fixture root under the system temp directory and removes
//!   it on drop; it does not test permission errors or non-UTF-8 paths.
//! - The binary file is a placeholder; only path selection is asserted.
//!
//! Because: the resolution order is shared by every Element that spawns a
//! sibling binary.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

/// A scratch workspace root, removed when the test ends.
struct Fixture {
	Root:PathBuf,
}

impl Fixture {
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("build-binary-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("root");

		Self { Root }
	}

	fn Put(&self, Kind:&str, Name:&str) -> String {
		let Dir = self.Root.join("Target").join(Kind);

		std::fs::create_dir_all(&Dir).expect("dir");

		let Path = Dir.join(Name);

		std::fs::write(&Path, "bin").expect("file");

		Path.to_string_lossy().to_string()
	}
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

#[test]
fn a_debug_build_prefers_the_debug_binary() {
	let Fixture = Fixture::New("debug");

	let Debug = Fixture.Put("debug", "Rest");

	let _Release = Fixture.Put("release", "Rest");

	assert_eq!(Constructive::Binary::Fn("Rest", &Fixture.Root, false), Debug);
}

#[test]
fn a_release_build_prefers_the_release_binary() {
	let Fixture = Fixture::New("release");

	let _Debug = Fixture.Put("debug", "Maintain");

	let Release = Fixture.Put("release", "Maintain");

	assert_eq!(
		Constructive::Binary::Fn("Maintain", &Fixture.Root, true),
		Release
	);
}

#[test]
fn the_other_directory_is_the_fallback() {
	let Fixture = Fixture::New("fallback");

	let Release = Fixture.Put("release", "Rest");

	assert_eq!(Constructive::Binary::Fn("Rest", &Fixture.Root, false), Release);

	let Debug = Fixture.Put("debug", "Maintain");

	assert_eq!(
		Constructive::Binary::Fn("Maintain", &Fixture.Root, true),
		Debug
	);
}

#[test]
fn a_missing_binary_falls_back_to_the_path() {
	let Fixture = Fixture::New("path");

	assert_eq!(Constructive::Binary::Fn("Rest", &Fixture.Root, false), "Rest");

	assert_eq!(
		Constructive::Binary::Fn("Maintain", &Fixture.Root, true),
		"Maintain"
	);
}

#[test]
fn a_found_binary_is_absolute() {
	let Fixture = Fixture::New("absolute");

	let Found = Fixture.Put("debug", "Rest");

	let Resolved = Constructive::Binary::Fn("Rest", &Fixture.Root, false);

	assert_eq!(Resolved, Found);

	assert!(
		std::path::Path::new(&Resolved).is_absolute(),
		"a target binary resolves under the root, not the caller's cwd: \
		 {Resolved}"
	);
}

#[test]
fn the_platform_executable_suffix_is_found() {
	let Fixture = Fixture::New("suffix");

	let Name = format!("Rest{}", std::env::consts::EXE_SUFFIX);

	let Found = Fixture.Put("debug", &Name);

	assert_eq!(Constructive::Binary::Fn("Rest", &Fixture.Root, false), Found);
}
