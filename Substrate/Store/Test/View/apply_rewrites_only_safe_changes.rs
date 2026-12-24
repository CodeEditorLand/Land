//! # LibraryStore::Test::View::apply_rewrites_only_safe_changes: apply rewrites only safe changes
//!
//! ## Contract
//!
//! - `Fn` pins the `apply_rewrites_only_safe_changes` case as authored.

#[test]
fn Fn() {
	let At = Scratch("apply");

	View::Write(
		&At,
		&[Row("Store/Services", "Store", &["Service"], "Services.md")],
	)
	.expect("write views");

	let Stored = Migration::Stored_Schema::Fn(&At, "views").expect("stored schema");

	assert_eq!(Stored.as_deref(), Some("Land.Knowledge.View/dev"));

	let Err(Why) =
		Migration::Apply::Fn(&At, "views", "Land.Knowledge.View/v2", "DropColumn")
	else {
		panic!("an unsafe change must be refused");
	};

	assert!(Why.contains("DropColumn"), "names the change: {Why}");

	let Applied =
		Migration::Apply::Fn(&At, "views", "Land.Knowledge.View/v2", "AddTable")
			.expect("apply safe change");

	assert!(Applied);

	assert_eq!(
		Migration::Stored_Schema::Fn(&At, "views").expect("stored").as_deref(),
		Some("Land.Knowledge.View/v2")
	);

	assert!(
		!Migration::Apply::Fn(&At, "views", "Land.Knowledge.View/v2", "AddTable")
			.expect("no-op")
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Build::Migration;
use LibraryStore::Projection::View;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::View::Row::Fn as Row;
