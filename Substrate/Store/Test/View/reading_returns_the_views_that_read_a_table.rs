//! # LibraryStore::Test::View::reading_returns_the_views_that_read_a_table: reading returns the views that read a table
//!
//! ## Contract
//!
//! - `Fn` pins the `reading_returns_the_views_that_read_a_table` case as authored.

#[test]
fn Fn() {
	let At = Scratch("reading");

	View::Write(
		&At,
		&[
			Row(
				"Store/Services",
				"Store",
				&["Service", "Boundary"],
				"Services.md",
			),
			Row("Store/Schemas", "Store", &["Schema"], "Schemas.md"),
			Row("Store/Both", "Store", &["Schema", "Service"], "Both.md"),
		],
	)
	.expect("write views");

	let By_Schema = View::Reading::Fn(&At, "Schema").expect("reading schema");

	let IDs:Vec<&str> = By_Schema.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(IDs, vec!["Store/Both", "Store/Schemas"]);

	let By_Menu = View::Reading::Fn(&At, "Menu").expect("reading menu");

	assert!(By_Menu.is_empty());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Build::Migration;
use LibraryStore::Projection::View;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::View::Row::Fn as Row;
