//! # Store::Column test: typed columns derive from Schema property signatures

use std::path::PathBuf;

use Store::{Column, Schema};

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"land-store-column-{Name}-{}.redb",
		std::process::id()
	));

	let _ = std::fs::remove_file(&At);

	At
}

fn Member(Name:&str, Kind:&str, Signature:&str) -> Schema::Member {
	Schema::Member {
		Name:Name.to_string(),
		Kind:Kind.to_string(),
		Signature:Signature.to_string(),
	}
}

#[test]
fn derive_reads_property_signatures_and_indexes_fold_flags() {
	let At = Scratch("derive");

	Schema::Write(
		&At,
		&[Schema::Type {
			Id:"editor#Position".to_string(),
			Kind:"interface".to_string(),
			Name:"Position".to_string(),
			Module:"editor".to_string(),
			Line:Some(1),
			SourceSha256:None,
			Side:"both".to_string(),
			Extends:vec![],
			Members:vec![
				Member("line", "property", "readonly line: number;"),
				Member("column", "property", "readonly column: number;"),
				Member("wrap", "property", "wrap?: boolean = false;"),
				Member("toString", "method", "toString(): string;"),
			],
			Holes:vec![],
			Derivation:"test".to_string(),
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
