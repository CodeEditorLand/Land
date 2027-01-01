//! # LibraryStore::Test::Index::derive_folds_primary_and_unique_columns_into_indexes: derive folds primary and unique columns into indexes
//!
//! ## Contract
//!
//! - `Fn` pins the `derive_folds_primary_and_unique_columns_into_indexes` case
//!   as authored.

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

	assert!(
		Rows.iter()
			.find(|Each| Each.Name == "Position/Unique/column")
			.is_some()
	);

	assert_eq!(Index::Write(&At, &Rows).expect("write indexes"), 2);

	assert_eq!(
		Index::For_Table::Fn(&At, "Position").expect("for table").len(),

		2
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Projection::{Column, Index};

use crate::Support::{
	Projection::Index::Row::Fn as Row,
	Shared::Scratch::Fn as Scratch,
};
