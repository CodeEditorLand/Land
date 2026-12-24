//! # LibraryStore::Test::Index::derive_folds_primary_and_unique_columns_into_indexes: derive folds primary and unique columns into indexes
//!
//! ## Contract
//!
//! - `Fn` pins the `derive_folds_primary_and_unique_columns_into_indexes` case as authored.

use std::path::PathBuf;
use LibraryStore::Projection::Column;
use LibraryStore::Projection::Index;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::Index::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("derive");

	Column::Write(&At, &[Row("line", true, false), Row("column", false, true)])
		.expect("write columns");

	let Rows = Index::Derive::Fn(&At).expect("derive");

	assert_eq!(Rows.len(), 2);

	let Primary = Rows.iter().find(|Each| Each.Name == "Position/Primary");

	assert!(Primary.is_some());

	assert!(Primary.unwrap().Unique);

	let Unique = Rows.iter().find(|Each| Each.Name == "Position/Unique/column");

	assert!(Unique.is_some());

	let Count = Index::Write(&At, &Rows).expect("write indexes");

	assert_eq!(Count, 2);

	let For = Index::For_Table::Fn(&At, "Position").expect("for table");

	assert_eq!(For.len(), 2);

	let _ = std::fs::remove_file(&At);
}
