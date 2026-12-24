//! # LibraryStore::Test::ExportDialectCheck::an_export_must_name_a_declared_dialect_operation: an export must name a declared dialect operation
//!
//! ## Contract
//!
//! - `Fn` pins the `an_export_must_name_a_declared_dialect_operation` case as authored.

use std::path::Path;
use LibraryStore::Build::Check;
use LibraryStore::Interface::Dialect;
use LibraryStore::Interface::Export;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::ExportDialectCheck::Dialect_Row::Fn as Dialect_Row;
use crate::Support::Interface::ExportDialectCheck::Export_Row::Fn as Export_Row;
use crate::Support::Interface::ExportDialectCheck::Seed_Selection::Fn as Seed_Selection;
use crate::Support::Interface::ExportDialectCheck::Findings::Fn as Findings;

#[test]
fn Fn() {
	let At = Scratch("export-dialect-check");

	assert!(
		Check::Evaluators::Fn()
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
