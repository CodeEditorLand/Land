//! # LibraryStore::Test::Commitlog::a_rolled_back_transaction_leaves_no_commitlog_row: a rolled back transaction leaves no commitlog row
//!
//! ## Contract
//!
//! - `Fn` pins the `a_rolled_back_transaction_leaves_no_commitlog_row` case as authored.

use std::path::PathBuf;
use LibraryStore::Flow::Commitlog;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Commitlog::Entry::Fn as Entry;

#[test]
fn Fn() {
	let At = Scratch("rollback");

	let Hook = LibraryStore::Flow::Hook::Type {
		Event:"Write".to_string(),

		ID:"Store/Host_Entry/Bad".to_string(),

		Module:"Store".to_string(),

		Order:1,

		Phase:"After".to_string(),

		Reducer:"No::Such_Reducer".to_string(),

		Table:"Host_Entry".to_string(),
	};

	LibraryStore::Flow::Hook::Write(&At, &[Hook]).expect("write hook");

	let Before = Commitlog::Read(&At).expect("read commitlog").len();

	assert!(LibraryStore::Interface::Host::Declaration::Entry::Write(&At, &[Entry()]).is_err());

	let After = Commitlog::Read(&At).expect("read commitlog").len();

	assert_eq!(Before, After, "the rolled-back write appended no row");

	let _ = std::fs::remove_file(&At);
}
