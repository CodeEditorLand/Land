//! # LibraryStore::Test::Column: typed columns derived from schema property signatures
//!
//! ## Contract
//!
//! - `Column::Derive(<Store>) -> Result` MUST create one column per property
//!   member, skipping method members, and MUST read `Type` and `Default` from
//!   the signature (`readonly line: number;` yields type `number`; `wrap?:
//!   boolean = false;` yields type `boolean` and default `false`).
//! - `Column::Write(<Store>, <Rows>)` MUST persist the rows and return the
//!   count.
//! - `Column::Columns(<Store>, <Table>)` MUST return the stored columns in name
//!   order.
//! - `Column::Indexes(<Store>)` MUST fold `Primary` flags into a
//!   `<Table>/Primary` index listing the primary column names.
//! - `Derive` MUST deduplicate columns by table and name across two schemas of
//!   the same name (mechanism: keyed map).
//!
//! ## Limits
//!
//! - Parses only simple `name: type` and `name?: type = default` signatures;
//!   unions and generics are not covered.
//! - Scratch files are removed at the end of each test.
//!
//! Because: column derivation is the schema-to-table projection other store
//! queries read.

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

use LibraryStore::{Column, Schema};

mod Support;

use Support::Scratch;

fn Member(Name:&str, Kind:&str, Signature:&str) -> Schema::Member {
	Schema::Member {
		Kind:Kind.to_string(),

		Name:Name.to_string(),

		Signature:Signature.to_string(),
	}
}

#[test]
fn derive_reads_property_signatures_and_indexes_fold_flags() {
	let At = Scratch("derive");

	Schema::Write(
		&At,
		&[Schema::Type {
			Derivation:"test".to_string(),
			Extends:vec![],
			Holes:vec![],
			ID:"editor#Position".to_string(),
			Kind:"interface".to_string(),
			Line:Some(1),
			Members:vec![
				Member("line", "property", "readonly line: number;"),
				Member("column", "property", "readonly column: number;"),
				Member("wrap", "property", "wrap?: boolean = false;"),
				Member("toString", "method", "toString(): string;"),
			],
			Module:"editor".to_string(),
			Name:"Position".to_string(),
			Side:"both".to_string(),
			SourceSha256:None,
		}],
	)
	.expect("write schema");

	let Rows = Column::Derive(&At).expect("derive");

	assert_eq!(Rows.len(), 3, "methods are skipped");

	let Position = Column::Columns(&At, "Position").expect("columns");

	let _ = Position;

	let Count = Column::Write(&At, &Rows).expect("write columns");

	assert_eq!(Count, 3);

	let Columns = Column::Columns(&At, "Position").expect("columns");

	assert_eq!(Columns[0].Name, "line");

	assert_eq!(Columns[0].Type, "number");

	assert_eq!(Columns[1].Name, "column");

	assert_eq!(Columns[2].Name, "wrap");

	assert_eq!(Columns[2].Type, "boolean");

	assert_eq!(Columns[2].Default, "false");

	let mut Primary = Columns[0].clone();

	Primary.Primary = true;

	Column::Write(&At, &[Primary]).expect("write primary");

	let Indexes = Column::Indexes(&At).expect("indexes");

	assert_eq!(Indexes.len(), 1);

	assert_eq!(Indexes[0].Name, "Position/Primary");

	assert_eq!(Indexes[0].Columns, vec!["line"]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn derive_dedupes_columns_across_two_schemas_of_one_name() {

	let At = Scratch("dedupe");

	let Row = |ID:&str, Module:&str, Members:Vec<Schema::Member>| {
		Schema::Type {
			Derivation:"test".to_string(),

			Extends:vec![],

			Holes:vec![],

			ID:ID.to_string(),

			Kind:"interface".to_string(),

			Line:Some(1),

			Members,

			Module:Module.to_string(),

			Name:"Position".to_string(),

			Side:"both".to_string(),

			SourceSha256:None,
		}
	};

	Schema::Write(
		&At,

		&[
			Row(
				"a#Position",

				"a",

				vec![
					Member("line", "property", "readonly line: number;"),

					Member("column", "property", "readonly column: number;"),
				],
			),

			Row(
				"b#Position",

				"b",

				vec![
					Member("line", "property", "readonly line: number;"),

					Member("offset", "property", "readonly offset: number;"),
				],
			),
		],
	)
	.expect("write schemas");

	let Rows = Column::Derive(&At).expect("derive");

	assert_eq!(Rows.len(), 3, "one column per table/name, no duplicate key");

	let Count = Column::Write(&At, &Rows).expect("writes deduped columns");

	assert_eq!(Count, 3);

	let Names:Vec<String> = Column::Columns(&At, "Position")
		.expect("columns")
		.into_iter()
		.map(|Each| Each.Name)
		.collect();

	assert_eq!(Names, vec!["line", "offset", "column"]);

	let _ = std::fs::remove_file(&At);
}
