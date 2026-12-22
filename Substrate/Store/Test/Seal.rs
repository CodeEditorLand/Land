//! # LibraryStore::Test::Seal: digest convention, required fields, closed sets and row lookup
//!
//! ## Contract
//!
//! - `Operational::Seal::Digest(<Parts>)` MUST join the parts with `|` and
//!   equal `Model::Digest_Of` over the same joined text.
//! - `Operational::Seal::Require(<Subject>, <Fields>)` MUST refuse an empty
//!   field naming `<Subject>` and the missing field (mechanism: `Result`).
//! - `Operational::Seal::One_Of(<Subject>, <ID>, <Field>, <Value>, <Allowed>)`
//!   MUST refuse a value outside the set naming the field and value (mechanism:
//!   `Result`).
//! - `Operational::Seal::Sealed(<Subject>, <ID>, <Stored>, <Computed>)` MUST
//!   refuse a mismatch naming both digests (mechanism: `Result`).
//! - `Seal::Known(<At>, <Table>, <ID>)` MUST return whether the row exists.
//! - Source scans MUST find no hand-rolled seal checks in `Source` and no
//!   hand-rolled temp dirs in `Test` outside `Support`.
//!
//! ## Limits
//!
//! - The source scans inspect only top-level `.rs` entries of `Source`/`Test`,
//!   not subdirectories, and skip `Seal.rs`/`Emit.rs`/`Support.rs`.
//! - `Known` is checked on one mechanism row and an empty path.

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

use std::path::Path;

use LibraryStore::{Mechanism, Seal};

mod Support;

use Support::Scratch;

#[test]
fn Digest_Joins_The_Parts_With_A_Pipe() {
	assert_eq!(
		Operational::Seal::Digest(&["a", "b", "c"]),
		Projective::File::Digest_Of("a|b|c")
	);
}

#[test]
fn Require_Names_The_Missing_Field() {
	assert!(
		Operational::Seal::Require("a rule", &[("Id", "r"), ("Target", "t")])
			.is_ok()
	);

	let Error =
		Operational::Seal::Require("a rule", &[("Id", "r"), ("Target", "")])
			.expect_err("an empty field refuses");

	assert_eq!(Error, "a rule needs a Target");
}

#[test]
fn One_Of_Refuses_A_Value_Outside_The_Set() {
	assert!(
		Operational::Seal::One_Of("rule", "R", "kind", "Not", &["Not", "All"])
			.is_ok()
	);

	let Error = Operational::Seal::One_Of(
		"rule",
		"R",
		"kind",
		"Maybe",
		&["Not", "All"],
	)
	.expect_err("an unknown value refuses");

	assert_eq!(Error, "rule `R` has unknown kind `Maybe`");
}

#[test]
fn Sealed_Compares_Stored_And_Computed() {
	assert!(Operational::Seal::Sealed("rule", "R", "abc", "abc").is_ok());

	let Error = Operational::Seal::Sealed("rule", "R", "abc", "def")
		.expect_err("a mismatched digest refuses");

	assert_eq!(Error, "rule `R` digest `abc` != computed `def`");
}

#[test]
fn Known_Reads_A_Written_Row_And_False_When_Absent() {
	assert!(!Seal::Known(
		Path::new(""),
		Tabular::Table::Mechanism,
		"channel-registration"
	));

	let At = Scratch("seal");

	Mechanism::Write(&At, &Mechanism::Defaults()).expect("writes mechanisms");

	assert!(Seal::Known(
		&At,
		Tabular::Table::Mechanism,
		"channel-registration"
	));

	assert!(!Seal::Known(&At, Tabular::Table::Mechanism, "nowhere"));

	let _ = std::fs::remove_file(&At);
}

#[test]
fn No_Hand_Seal_In_Store_Source() {
	let Dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Source");

	let mut Bad:Vec<String> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(&Dir) else {
		return;
	};

	for Each in Entries.flatten() {
		let At = Each.path();

		let Some(Name) = At.file_name().and_then(|Each| Each.to_str()) else {
			continue;
		};

		if At.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if Name == "Seal.rs" || Name == "Emit.rs" {
			continue;
		}

		let Text = std::fs::read_to_string(&At).unwrap_or_default();

		for (Index, Line) in Text.lines().enumerate() {
			let Trim = Line.trim_start();

			if Trim.starts_with("//") {
				continue;
			}

			if Line.contains("for (Field, Value) in")
				|| Line.contains("!= Computed")
				|| Line.contains("Model::Digest_Of(&format!")
				|| Line.contains("S!(crate::Family::Has_Row")
			{
				Bad.push(format!("{}:{}", At.display(), Index + 1));
			}
		}
	}

	assert!(
		Bad.is_empty(),
		"hand-rolled seal checks in Store code (use Store::Seal): {Bad:?}"
	);
}

#[test]
fn No_Hand_Scratch_In_Store_Tests() {
	let Dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Test");

	let mut Bad:Vec<String> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(&Dir) else {
		return;
	};

	for Each in Entries.flatten() {
		let At = Each.path();

		let Some(Name) = At.file_name().and_then(|Each| Each.to_str()) else {
			continue;
		};

		if At.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if Name == "Support.rs" {
			continue;
		}

		let Text = std::fs::read_to_string(&At).unwrap_or_default();

		for (Index, Line) in Text.lines().enumerate() {
			let Trim = Line.trim_start();

			if Trim.starts_with("//") {
				continue;
			}

			let Needle = ["std::env::", "temp_dir"].concat();

			if Line.contains(&Needle) {
				Bad.push(format!("{}:{}", At.display(), Index + 1));
			}
		}
	}

	assert!(
		Bad.is_empty(),
		"hand-rolled temp dirs in Store tests (use Support::Scratch/Fixture): \
		 {Bad:?}"
	);
}
