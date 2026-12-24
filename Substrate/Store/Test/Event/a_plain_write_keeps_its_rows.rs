//! # LibraryStore::Test::Event::a_plain_write_keeps_its_rows: a plain write keeps its rows
//!
//! ## Contract
//!
//! - `Fn` pins the `a_plain_write_keeps_its_rows` case as authored.

use std::path::PathBuf;
use redb::TableDefinition;
use LibraryStore::Foundation::Family;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Foundation::Event::Probe::Const as Probe;
use crate::Support::Foundation::Event::Write::Fn as Write;

#[test]
fn Fn() {
	let At = Scratch("plain");

	Write(&At, false).expect("write plain");

	let Row =
		Family::Read_Rows::Fn::<String>(&At, Probe, |Each:&String| Each.clone())
			.expect("read probe");

	assert_eq!(Row.len(), 2);

	let _ = std::fs::remove_file(&At);
}
