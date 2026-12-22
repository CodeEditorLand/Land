//! # Tabular::Test::Address: artefact addresses under the Land root
//!
//! ## Contract
//!
//! - `Address::Root(<Store>)` MUST return the nearest ancestor holding
//!   `Element` and `Substrate`; outside the workspace it MUST fall back to the
//!   store's parent directory.
//! - `Address::Resolve(<Store>, <At>)` MUST return the normalised absolute path
//!   and repo-relative `/` text, resolving a relative address against the Land
//!   root, and MUST refuse an empty address, the root itself, or a path outside
//!   the root (mechanism: `Result`).
//! - `Address::Locate(<Store>, <Relative>)` MUST return the path under the Land
//!   root and MUST refuse an empty, absolute, parent-traversing or root-naming
//!   stored address (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses a temporary directory keyed by process id and removes it at the end;
//!   a panic leaves it behind.
//! - Exercises only lexical paths that exist as directories; symlink and
//!   permission cases are not covered.
//!
//! Because: `Resolve` and `Locate` are the two halves of one stored-address
//! convention, so they are pinned together.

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

use Tabular::Address;

fn Scratch(Name:&str) -> std::path::PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("TabularAddress-{Name}-{}.dir", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element")).expect("Element dir");
	std::fs::create_dir_all(Root.join("Substrate").join("Store"))
		.expect("Substrate dir");

	Root
}

#[test]
fn Root_Finds_Nearest_Land_Ancestor_And_Falls_Back_Outside() {
	let Root = Scratch("root");

	let Store = Root.join("Substrate").join("Store").join("Knowledge.redb");

	assert_eq!(Address::Root(&Store).unwrap(), Root);

	let Outside = std::env::temp_dir()
		.join(format!("TabularAddress-Outside-{}.dir", std::process::id()));

	let _ = std::fs::remove_dir_all(&Outside);

	let Outside_Store = Outside.join("Sub").join("Knowledge.redb");

	std::fs::create_dir_all(Outside_Store.parent().unwrap())
		.expect("outside store dir");

	assert_eq!(Address::Root(&Outside_Store).unwrap(), Outside.join("Sub"));

	let _ = std::fs::remove_dir_all(&Root);
	let _ = std::fs::remove_dir_all(&Outside);
}

#[test]
fn Resolve_Returns_Absolute_And_Relative_And_Resolves_Against_Root() {
	let Root = Scratch("resolve");

	let Store = Root.join("Substrate").join("Store").join("Knowledge.redb");

	let File =
		Root.join("Substrate").join("Store").join("Nested").join("Row.rs");

	let (Absolute, Relative) =
		Address::Resolve(&Store, &File.display().to_string())
			.expect("absolute resolve");

	assert_eq!(Absolute, File);

	assert_eq!(Relative, "Substrate/Store/Nested/Row.rs");

	let (From_Relative, Relative_Again) =
		Address::Resolve(&Store, "Substrate/Store/Nested/Row.rs")
			.expect("relative resolve");

	assert_eq!(From_Relative, File);

	assert_eq!(Relative_Again, "Substrate/Store/Nested/Row.rs");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Resolve_Refuses_Empty_Root_And_Outside_Addresses() {
	let Root = Scratch("refuse");

	let Store = Root.join("Substrate").join("Store").join("Knowledge.redb");

	assert!(Address::Resolve(&Store, "").is_err());

	assert!(Address::Resolve(&Store, &Root.display().to_string()).is_err());

	assert!(
		Address::Resolve(
			&Store,
			&Root
				.parent()
				.unwrap()
				.join(format!(
					"TabularAddress-Outside-{}.rs",
					std::process::id()
				))
				.display()
				.to_string()
		)
		.is_err()
	);

	assert!(Address::Resolve(&Store, "../outside.rs").is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Locate_Reverses_Resolve_And_Refuses_Untrusted_Stored_Addresses() {
	let Root = Scratch("locate");

	let Store = Root.join("Substrate").join("Store").join("Knowledge.redb");

	assert_eq!(
		Address::Locate(&Store, "Substrate/Store/Nested/Row.rs").unwrap(),
		Root.join("Substrate").join("Store").join("Nested").join("Row.rs")
	);

	assert!(Address::Locate(&Store, "").is_err());

	assert!(Address::Locate(&Store, "/absolute/row.rs").is_err());

	assert!(Address::Locate(&Store, "Substrate/../outside.rs").is_err());

	assert!(Address::Locate(&Store, ".").is_err());

	assert!(Address::Locate(&Store, "./").is_err());

	let _ = std::fs::remove_dir_all(&Root);
}
