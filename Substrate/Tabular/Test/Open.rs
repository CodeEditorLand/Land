//! # Tabular::Test::Open: one writer, many read-only readers
//!
//! ## Contract
//!
//! - `Open::Write(<Store>)` MUST create an absent store and reopen an existing
//!   store without truncating its rows, both in `SingleWriter` mode.
//! - `Open::Read(<Store>)` MUST open an existing store read-only and see the
//!   rows committed by a writer.
//! - `Open::Read(<Store>)` MUST refuse an absent store and MUST NOT create the
//!   file (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses a temporary file keyed by process id and removes it at the end; a
//!   panic leaves it behind.
//! - Exercises one writer and one reader sequentially; concurrent processes and
//!   corruption cases are not covered.
//!
//! Because: a reader that silently creates an empty store would hide a missing
//! publication, so absent-store refusal is pinned.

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

use redb::{ReadableDatabase, ReadableTable};
use Tabular::{Open, Table};

fn Scratch(Name:&str) -> std::path::PathBuf {
	let At = std::env::temp_dir()
		.join(format!("TabularOpen-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

#[test]
fn Write_Creates_An_Absent_Store_And_Reopens_Existing_Rows() {
	let At = Scratch("create-reopen");

	assert!(!At.is_file());

	let Db = Open::Write(&At).expect("create store");

	assert!(At.is_file());

	{
		let Write = Db.begin_write().expect("begin write");

		{
			let mut Source =
				Write.open_table(Table::Source).expect("open table");

			Source
				.insert("Element/File", b"{\"Path\":\"a.rs\"}".as_slice())
				.expect("insert row");
		}

		Write.commit().expect("commit");
	}

	drop(Db);

	let Db = Open::Write(&At).expect("reopen store");

	let Read = Db.begin_read().expect("begin read");

	let Source = Read.open_table(Table::Source).expect("open table");

	let Row = Source.get("Element/File").expect("get row").expect("row exists");

	assert_eq!(Row.value(), b"{\"Path\":\"a.rs\"}");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Read_Sees_Committed_Rows() {
	let At = Scratch("read");

	let Db = Open::Write(&At).expect("create store");

	{
		let Write = Db.begin_write().expect("begin write");

		{
			let mut Route = Write.open_table(Table::Route).expect("open table");

			Route.insert("main", b"{}".as_slice()).expect("insert row");
		}

		Write.commit().expect("commit");
	}

	drop(Db);

	let Db = Open::Read(&At).expect("open read-only");

	let Read = Db.begin_read().expect("begin read");

	let Route = Read.open_table(Table::Route).expect("open table");

	let Row = Route.get("main").expect("get row").expect("row exists");

	assert_eq!(Row.value(), b"{}");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Read_Refuses_An_Absent_Store_Without_Creating_It() {
	let At = Scratch("absent");

	assert!(!At.is_file());

	let Fault = match Open::Read(&At) {
		Ok(_) => panic!("absent store must error"),
		Err(Fault) => Fault,
	};

	assert!(Fault.contains("store absent"), "got: {Fault}");

	assert!(!At.is_file());
}
