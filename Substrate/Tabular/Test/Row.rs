//! # Tabular::Test::Row: table reads, ordered parallel parse and row digests
//!
//! ## Contract
//!
//! - `Row::Bytes(<Read>, <Table>)` MUST drain a table into owned `(key, bytes)`
//!   rows, MUST return an empty vector for an absent table, and MUST refuse a
//!   table that cannot be opened for a reason other than absence (mechanism:
//!   `Result`).
//! - `Row::Parse(<Rows>, <Fault>)` MUST parse every row and MUST preserve the
//!   input order on both the inline and parallel paths, propagating the
//!   caller's fault text (mechanism: `Result`).
//! - `Row::Digest(<Rows>, <Key>)` MUST hash canonical `(key, JSON bytes)` pairs
//!   independently of the input order.
//!
//! ## Limits
//!
//! - Uses one temporary store keyed by process id and removes it at the end; a
//!   panic leaves it behind.
//! - Exercises up to 200 rows and one type-mismatch fault; concurrent readers
//!   and corrupt values are not covered.
//!
//! Because: order preservation and absent-table emptiness are the two silent
//! failure modes of the parallel read path.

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
use serde::Serialize;
use Tabular::{Open, Row, Table};

fn Scratch(Name:&str) -> std::path::PathBuf {
	let At = std::env::temp_dir()
		.join(format!("TabularRow-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

#[test]
fn Bytes_Drains_Rows_And_Returns_Empty_For_An_Absent_Table() {
	let At = Scratch("bytes");

	let Db = Open::Write(&At).expect("create store");

	{
		let Write = Db.begin_write().expect("begin write");

		{
			let mut Source = Write.open_table(Table::Source).expect("open table");

			Source.insert("c", b"{\"n\":3}".as_slice()).expect("insert c");

			Source.insert("a", b"{\"n\":1}".as_slice()).expect("insert a");

			Source.insert("b", b"{\"n\":2}".as_slice()).expect("insert b");
		}

		Write.commit().expect("commit");
	}

	drop(Db);

	let Db = Open::Read(&At).expect("open read-only");

	let Read = Db.begin_read().expect("begin read");

	let Rows = Row::Bytes(&Read, Table::Source).expect("read rows");

	assert_eq!(
		Rows,
		vec![
			(String::from("a"), b"{\"n\":1}".to_vec()),
			(String::from("b"), b"{\"n\":2}".to_vec()),
			(String::from("c"), b"{\"n\":3}".to_vec()),
		]
	);

	assert!(Row::Bytes(&Read, Table::Route).unwrap().is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Bytes_Refuses_A_Table_Open_Type_Mismatch() {
	let At = Scratch("mismatch");

	const Odd:redb::TableDefinition<'static, &'static str, u64> =
		redb::TableDefinition::new("Metadata");

	let Db = Open::Write(&At).expect("create store");

	{
		let Write = Db.begin_write().expect("begin write");

		{
			let mut Table = Write.open_table(Odd).expect("open odd table");

			Table.insert("k", 1u64).expect("insert odd row");
		}

		Write.commit().expect("commit");
	}

	drop(Db);

	let Db = Open::Read(&At).expect("open read-only");

	let Read = Db.begin_read().expect("begin read");

	let Fault = Row::Bytes(&Read, Table::Metadata).expect_err("type mismatch");

	assert!(!Fault.is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Parse_Preserves_Order_On_Inline_And_Parallel_Paths() {
	let Small = vec![
		(String::from("b"), vec![2u8]),
		(String::from("a"), vec![1u8]),
		(String::from("c"), vec![3u8]),
	];

	let Small_Parsed = Row::Parse(Small, |Key, Bytes| {
		Ok(format!("{Key}:{}", Bytes[0]))
	})
	.expect("small parse");

	assert_eq!(Small_Parsed, vec!["b:2", "a:1", "c:3"]);

	let Large:Vec<(String, Vec<u8>)> = (0..200)
		.map(|Index| (format!("{Index:03}"), vec![Index as u8]))
		.collect();

	let Large_Parsed = Row::Parse(Large, |Key, Bytes| {
		Ok(format!("{Key}:{}", Bytes[0]))
	})
	.expect("large parse");

	let Expected:Vec<String> = (0..200)
		.map(|Index| format!("{Index:03}:{}", Index as u8))
		.collect();

	assert_eq!(Large_Parsed, Expected);
}

#[test]
fn Parse_Propagates_The_Caller_Fault_Text() {
	let Rows = vec![(String::from("ok"), vec![1u8]), (String::from("bad"), vec![2u8])];

	let Fault = Row::Parse(Rows, |Key, _| {
		if Key == "bad" {
			Err(format!("row {Key} is unreadable"))
		} else {
			Ok(Key.to_string())
		}
	})
	.expect_err("bad row must error");

	assert!(Fault.contains("row bad is unreadable"), "got: {Fault}");

	let Large:Vec<(String, Vec<u8>)> = (0..200)
		.map(|Index| (format!("{Index:03}"), vec![Index as u8]))
		.collect();

	let Fault = Row::Parse(Large, |Key, _| {
		if Key == "150" {
			Err(String::from("parallel row failed"))
		} else {
			Ok(Key.to_string())
		}
	})
	.expect_err("parallel bad row must error");

	assert!(Fault.contains("parallel row failed"), "got: {Fault}");
}

#[derive(Serialize)]
struct Item {
	Id:String,

	N:u32,
}

#[test]
fn Digest_Is_Order_Independent_And_Matches_Canonical_Row_Hash() {
	let First = vec![
		Item { Id:String::from("b"), N:2 },

		Item { Id:String::from("a"), N:1 },
	];

	let Second = vec![
		Item { Id:String::from("a"), N:1 },

		Item { Id:String::from("b"), N:2 },
	];

	let One = Row::Digest(&First, |Each| Each.Id.clone()).expect("digest first");

	let Two = Row::Digest(&Second, |Each| Each.Id.clone()).expect("digest second");

	assert_eq!(One, Two);

	assert_eq!(One.len(), 64);

	assert!(
		One.chars()
			.all(|Each| Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase())
	);

	let Pairs = vec![
		(
			String::from("a"),
			serde_json::to_vec(&Second[0]).expect("encode a"),
		),
		(
			String::from("b"),
			serde_json::to_vec(&Second[1]).expect("encode b"),
		),
	];

	assert_eq!(One, Kernel::Identity::Digest_Rows(Pairs));

	let Changed = vec![
		Item { Id:String::from("b"), N:2 },

		Item { Id:String::from("a"), N:9 },
	];

	let Other = Row::Digest(&Changed, |Each| Each.Id.clone()).expect("digest changed");

	assert_ne!(One, Other);
}
