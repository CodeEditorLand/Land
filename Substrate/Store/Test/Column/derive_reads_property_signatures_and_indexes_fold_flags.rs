//! # LibraryStore::Test::Column::derive_reads_property_signatures_and_indexes_fold_flags: derive reads property signatures and indexes fold flags
//!
//! ## Contract
//!
//! - `Fn` pins the `derive_reads_property_signatures_and_indexes_fold_flags`
//!   case as authored.

#[test]
fn Fn() {
	let At = Scratch("derive");

	Schema::Write(
		&At,
		&[Schema::Type {
			Derivation: "test".to_string(),
			Extends: vec![],
			Holes: vec![],
			ID: "editor#Position".to_string(),
			Kind: "interface".to_string(),
			Line: Some(1),
			Members: vec![
				Member("line", "property", "readonly line: number;"),
				Member("column", "property", "readonly column: number;"),
				Member("wrap", "property", "wrap?: boolean = false;"),
				Member("toString", "method", "toString(): string;"),
			],
			Module: "editor".to_string(),
			Name: "Position".to_string(),
			Side: "both".to_string(),
			SourceSHA256: None,
		}],
	)
	.expect("write schema");

	let Rows = Column::Derive::Fn(&At).expect("derive");

	assert_eq!(Rows.len(), 3, "methods are skipped");

	let _ = Column::Columns::Fn(&At, "Position").expect("columns");

	assert_eq!(Column::Write(&At, &Rows).expect("write columns"), 3);

	let Columns = Column::Columns::Fn(&At, "Position").expect("columns");

	assert_eq!(Columns[0].Name, "line");

	assert_eq!(Columns[0].Type, "number");

	assert_eq!(Columns[1].Name, "column");

	assert_eq!(Columns[2].Name, "wrap");

	assert_eq!(Columns[2].Type, "boolean");

	assert_eq!(Columns[2].Default, "false");

	let mut Primary = Columns[0].clone();

	Primary.Primary = true;

	Column::Write(&At, &[Primary]).expect("write primary");

	let Indexes = Column::Indexes::Fn(&At).expect("indexes");

	assert_eq!(Indexes.len(), 1);

	assert_eq!(Indexes[0].Name, "Position/Primary");

	assert_eq!(Indexes[0].Columns, vec!["line"]);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::{Contract::Schema, Projection::Column};

use crate::Support::{
	Projection::Column::Member::Fn as Member,
	Shared::Scratch::Fn as Scratch,
};
