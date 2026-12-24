//! # LibraryStore::Test::Event::an_event_write_leaves_no_rows_behind: an event write leaves no rows behind
//!
//! ## Contract
//!
//! - `Fn` pins the `an_event_write_leaves_no_rows_behind` case as authored.

use std::path::PathBuf;
use redb::TableDefinition;
use LibraryStore::Foundation::Family;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Foundation::Event::Probe::Const as Probe;
use crate::Support::Foundation::Event::Write::Fn as Write;

#[test]
fn Fn() {
	let At = Scratch("event");

	Write(&At, true).expect("write event");

	let Row =
		Family::Read_Rows::Fn::<String>(&At, Probe, |Each:&String| Each.clone())
			.expect("read probe");

	assert!(Row.is_empty(), "event rows are cleared at commit");

	let _ = std::fs::remove_file(&At);
}
