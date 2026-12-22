//! # LibraryStore::Test::View: incremental view refresh and the safe migration allow-list
//!
//! ## Contract
//!
//! - `View::Reading(<At>, <Table>)` MUST return the views that read `<Table>`.
//! - `View::Refresh(<At>, <ID>)` MUST compute a snapshot with per-read rows and
//!   a 64-character digest, and MUST refuse a view reading an unknown table
//!   naming the read (mechanism: `Result`).
//! - `View::Refresh_For(<At>, <Tables>)` MUST refresh only the views reading
//!   the listed tables.
//! - `Migration::Stored_Schema(<At>, <Projection>)` MUST default to
//!   `Land.Knowledge.View/dev`.
//! - `Migration::Apply` MUST apply only changes accepted by
//!   `Operational::Migration::Safe`, MUST refuse an unsafe change naming it,
//!   and MUST return `false` when the schema is already current (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `Operational::Migration::Safe` is sampled over five change names, not the
//!   exhaustive allow-list.
//! - Only the `views` projection and scratch stores are exercised.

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

use LibraryStore::{Migration, View};

mod Support;

use Support::Scratch;

fn Row(ID:&str, Element:&str, Reads:&[&str], Output:&str) -> View::Type {
	View::Type {
		Anonymous:false,

		Derivation:"test".to_string(),

		Element:Element.to_string(),

		ID:ID.to_string(),

		Key:String::new(),

		Output:Output.to_string(),

		Reads:Reads.iter().map(|Each| Each.to_string()).collect(),
	}
}

#[test]
fn reading_returns_the_views_that_read_a_table() {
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

	let By_Schema = View::Reading(&At, "Schema").expect("reading schema");

	let IDs:Vec<&str> = By_Schema.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(IDs, vec!["Store/Both", "Store/Schemas"]);

	let By_Menu = View::Reading(&At, "Menu").expect("reading menu");

	assert!(By_Menu.is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn refresh_computes_a_snapshot_and_refuses_unknown_reads() {

	let At = Scratch("refresh");

	View::Write(
		&At,

		&[
			Row(
				"Store/HostEntries",

				"Store",

				&["Host_Entry"],

				"HostEntries.md",
			),

			Row("Store/Bogus", "Store", &["NotATable"], "Bogus.md"),
		],
	)
	.expect("write views");

	let Snapshot = View::Refresh(&At, "Store/HostEntries").expect("refresh");

	assert_eq!(Snapshot.ID, "Store/HostEntries");

	assert_eq!(Snapshot.Reads.len(), 1);

	assert_eq!(Snapshot.Reads[0].0, "Host_Entry");

	assert_eq!(Snapshot.Digest.len(), 64);

	let Refreshed = View::Refresh_For(&At, &["Host_Entry".to_string()])
		.expect("refresh for");

	assert_eq!(Refreshed.len(), 1);

	assert_eq!(Refreshed[0].ID, "Store/HostEntries");

	let Err(Why) = View::Refresh(&At, "Store/Bogus") else {
		panic!("an unknown read must be refused");
	};

	assert!(Why.contains("NotATable"), "names the read: {Why}");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn apply_rewrites_only_safe_changes() {

	let At = Scratch("apply");

	View::Write(
		&At,

		&[Row("Store/Services", "Store", &["Service"], "Services.md")],
	)
	.expect("write views");

	let Stored = Migration::Stored_Schema(&At, "views").expect("stored schema");

	assert_eq!(Stored.as_deref(), Some("Land.Knowledge.View/dev"));

	let Err(Why) =
		Migration::Apply(&At, "views", "Land.Knowledge.View/v2", "DropColumn")

	else {
		panic!("an unsafe change must be refused");
	};

	assert!(Why.contains("DropColumn"), "names the change: {Why}");

	let Applied =
		Migration::Apply(&At, "views", "Land.Knowledge.View/v2", "AddTable")
			.expect("apply safe change");

	assert!(Applied);

	assert_eq!(
		Migration::Stored_Schema(&At, "views").expect("stored").as_deref(),

		Some("Land.Knowledge.View/v2")
	);

	assert!(
		!Migration::Apply(&At, "views", "Land.Knowledge.View/v2", "AddTable")
			.expect("no-op")
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn the_safe_change_allow_list_matches_spacetimedb() {

	assert!(Operational::Migration::Safe("AddTable"));

	assert!(Operational::Migration::Safe("PrivateToPublic"));

	assert!(Operational::Migration::Safe("RemoveUnique"));

	assert!(!Operational::Migration::Safe("DropColumn"));

	assert!(!Operational::Migration::Safe("RenameTable"));
}
