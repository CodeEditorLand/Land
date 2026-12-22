//! # LibraryStore::Test::Index: indexes derive from column primary/unique flags
//!
//! ## Contract
//!
//! - `Index::Derive(<At>)` MUST fold primary and unique column flags into
//!   `Position/Primary` and `Position/Unique/<Column>` index rows.
//! - `Index::Write(<At>, <Rows>)` MUST persist the rows, and
//!   `Index::For_Table(<At>, <Table>)` MUST return them for their table.
//! - Refuses derivation or persistence when the store cannot be read or written
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only the `Position` table with one primary and one unique column is
//!   exercised; composite and multi-column indexes are not covered.
//! - The test asserts index names and count, not the derived index payload.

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

use LibraryStore::{Column, Index};

mod Support;

use Support::Scratch;

fn Row(Name:&str, Primary:bool, Unique:bool) -> Column::Type {
	Column::Type {
		AutoInc:false,

		Default:String::new(),

		Name:Name.to_string(),

		Position:0,

		Primary,

		Table:"Position".to_string(),

		Type:"number".to_string(),

		Unique,
	}
}

#[test]
fn derive_folds_primary_and_unique_columns_into_indexes() {
	let At = Scratch("derive");

	Column::Write(&At, &[Row("line", true, false), Row("column", false, true)])
		.expect("write columns");

	let Rows = Index::Derive(&At).expect("derive");

	assert_eq!(Rows.len(), 2);

	let Primary = Rows.iter().find(|Each| Each.Name == "Position/Primary");

	assert!(Primary.is_some());

	assert!(Primary.unwrap().Unique);

	let Unique = Rows.iter().find(|Each| Each.Name == "Position/Unique/column");

	assert!(Unique.is_some());

	let Count = Index::Write(&At, &Rows).expect("write indexes");

	assert_eq!(Count, 2);

	let For = Index::For_Table(&At, "Position").expect("for table");

	assert_eq!(For.len(), 2);

	let _ = std::fs::remove_file(&At);
}
