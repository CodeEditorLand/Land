//! # Composite::Test::Closure: dependency and catalogue closure gate
//!
//! ## Contract
//!
//! - Composite's `[dependencies]` MUST be exactly `Evidential`, `Kernel` and
//!   `bbtree`; any other entry MUST fail `Dependencies_Are_The_Minimal_Closure`
//!   (mechanism: `assert_eq!` over the parsed manifest).
//! - `Catalogue::Validate()` MUST return `Ok(())` and `Catalogue::Count()` MUST
//!   be 48.
//! - The manifest reader MUST fail the test when `Cargo.toml` is missing or has
//!   no `[dependencies]` section (mechanism: `expect`).
//!
//! ## Limits
//!
//! - Parses only the `[dependencies]` section of the crate manifest; it does
//!   not inspect `[dev-dependencies]`, `[build-dependencies]` or workspace
//!   inheritance.
//! - It does not scan source imports for product crate names despite the
//!   historical note in this file; the dependency list is the enforced gate.
//!
//! Because: Composite sits below the product Elements and its closure must stay
//! minimal.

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

use Composite::Catalogue;

const ALLOWED_DEPENDENCIES:&[&str] = &["Evidential", "Kernel", "bbtree"];

fn Manifest() -> String {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
		.expect("Composite Cargo.toml")
}

#[test]
fn Dependencies_Are_The_Minimal_Closure() {
	let Text = Manifest();

	let Deps =
		Text.split("[dependencies]").nth(1).expect("dependencies section");

	let Deps = Deps.split("\n[").next().unwrap_or(Deps);

	let mut Found = Vec::new();

	for Line in Deps.lines() {
		let Line = Line.trim();

		if Line.is_empty() || Line.starts_with('#') {
			continue;
		}

		let Name = Line.split(['=', ' ']).next().unwrap_or("").trim();

		if !Name.is_empty() {
			Found.push(Name.to_string());
		}
	}

	Found.sort();

	let mut Allowed:Vec<String> =
		ALLOWED_DEPENDENCIES.iter().map(|Each| Each.to_string()).collect();

	Allowed.sort();

	assert_eq!(
		Found, Allowed,
		"Composite dependency closure must stay {{Evidential, Kernel, bbtree}}"
	);
}

#[test]
fn Catalogue_Is_Valid_And_Complete() {
	assert_eq!(Catalogue::Validate(), Ok(()));

	assert_eq!(Catalogue::Count(), 48);
}
