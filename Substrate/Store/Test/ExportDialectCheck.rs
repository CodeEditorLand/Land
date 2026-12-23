//! # LibraryStore::Test::ExportDialectCheck: every export names a declared dialect operation
//!
//! ## Contract
//!
//! - `Check::Run::Fn` MUST report no `Every_Export_Has_A_Dialect` diagnostic
//!   for an export whose dialect row exists and declares its operation, and
//!   MUST report one for an unknown dialect and one for an undeclared
//!   operation.
//!
//! ## Limits
//!
//! - One scratch store, one dialect row and one export row at a time; no
//!   Element or Exchange resolution is exercised.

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

use LibraryStore::{Check, Dialect, Export};

mod Support;

use Support::Scratch;

/// One valid dialect row.
fn Dialect_Row() -> Dialect::Type {
	let Record = Composite::Dialect::Dialect::New(
		"rest.assembly",
		"0.1",
		&["capability", "material"],
	);

	Dialect::From_Dialect(&Record)
}

/// One export row for the named dialect and operation.
fn Export_Row(ID:&str, Dialect:&str, Operation:&str) -> Export::Type {
	let Record = Composite::Export::Export::New(
		ID,
		"Rest",
		Dialect,
		Operation,
		"Composite/Assembly",
		"0.0.1",
		&[],
		&[],
		&["filesystem"],
		&["transform"],
		"Element/Rest/Configuration/Source/Assembly.rs",
	);

	Export::From_Export(&Record)
}

/// The active selection `Check::Run` reads.
fn Seed_Selection(At:&Path) {
	LibraryStore::Capability::Write(At, &LibraryStore::Capability::Defaults())
		.expect("capabilities");

	LibraryStore::Composition::Write(
		At,
		&LibraryStore::Composition::Defaults(),
	)
	.expect("compositions");

	LibraryStore::Selection::Write(At, &LibraryStore::Selection::Defaults())
		.expect("selection");
}

/// The `Every_Export_Has_A_Dialect` diagnostics of one check run.
fn Findings(At:&Path) -> Vec<Check::Diagnostic> {
	Check::Run::Fn(At)
		.expect("check run")
		.into_iter()
		.filter(|Each| Each.Check == "Every_Export_Has_A_Dialect")
		.collect()
}

#[test]
fn an_export_must_name_a_declared_dialect_operation() {
	let At = Scratch("export-dialect-check");

	assert!(
		Check::Evaluators()
			.iter()
			.any(|Each| Each == "Every_Export_Has_A_Dialect"),
		"the check has a registered evaluator"
	);

	Seed_Selection(&At);

	Dialect::Write(&At, &[Dialect_Row()]).expect("write dialect");

	Export::Write(
		&At,
		&[Export_Row("Rest/transform", "rest.assembly", "capability")],
	)
	.expect("write valid export");

	let Clean = Findings(&At);

	assert!(
		Clean.is_empty(),
		"an export with a declared dialect and operation is clean: {Clean:?}"
	);

	Export::Write(
		&At,
		&[Export_Row("Rest/unknown-dialect", "rest.unknown", "capability")],
	)
	.expect("write export with unknown dialect");

	let Unknown = Findings(&At);

	assert_eq!(
		Unknown.len(),
		1,
		"an unknown dialect is diagnosed once: {Unknown:?}"
	);

	assert_eq!(Unknown[0].Subject, "Rest/unknown-dialect");

	assert!(
		Unknown[0].Message.contains("rest.unknown"),
		"the diagnostic names the unknown dialect: {}",
		Unknown[0].Message
	);

	Export::Write(
		&At,
		&[Export_Row("Rest/unknown-operation", "rest.assembly", "undeclared")],
	)
	.expect("write export with undeclared operation");

	let Operation = Findings(&At);

	assert_eq!(
		Operation.len(),
		1,
		"an undeclared operation is diagnosed once: {Operation:?}"
	);

	assert_eq!(Operation[0].Subject, "Rest/unknown-operation");

	assert!(
		Operation[0].Message.contains("undeclared"),
		"the diagnostic names the undeclared operation: {}",
		Operation[0].Message
	);

	let _ = std::fs::remove_file(&At);
}
