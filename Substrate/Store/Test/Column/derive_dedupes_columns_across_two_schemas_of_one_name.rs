//! # LibraryStore::Test::Column::derive_dedupes_columns_across_two_schemas_of_one_name: derive dedupes columns across two schemas of one name
//!
//! ## Contract
//!
//! - `Fn` pins the `derive_dedupes_columns_across_two_schemas_of_one_name` case as authored.

#[test]
fn Fn() {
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

	let Rows = Column::Derive::Fn(&At).expect("derive");

	assert_eq!(Rows.len(), 3, "one column per table/name, no duplicate key");

	let Count = Column::Write(&At, &Rows).expect("writes deduped columns");

	assert_eq!(Count, 3);

	let Names:Vec<String> = Column::Columns::Fn(&At, "Position")
		.expect("columns")
		.into_iter()
		.map(|Each| Each.Name)
		.collect();

	assert_eq!(Names, vec!["line", "offset", "column"]);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Projection::Column;
use LibraryStore::Contract::Schema;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::Column::Member::Fn as Member;
