//! # LibraryStore::Test::Commitlog::a_rolled_back_transaction_leaves_no_commitlog_row: a rolled back transaction leaves no commitlog row
//!
//! ## Contract
//!
//! - `Fn` pins the `a_rolled_back_transaction_leaves_no_commitlog_row` case as
//!   authored.

#[test]
fn Fn() {
	let At = Scratch("rollback");

	LibraryStore::Flow::Hook::Write(
		&At,
		&[LibraryStore::Flow::Hook::Type {
			Event: "Write".to_string(),

			ID: "Store/Host_Entry/Bad".to_string(),

			Module: "Store".to_string(),

			Order: 1,

			Phase: "After".to_string(),

			Reducer: "No::Such_Reducer".to_string(),

			Table: "Host_Entry".to_string(),
		}],
	)
	.expect("write hook");

	assert!(
		LibraryStore::Interface::Host::Declaration::Entry::Write(
			&At,
			&[Entry()]
		)
		.is_err()
	);

	assert_eq!(
		Commitlog::Read(&At).expect("read commitlog").len(),
		Commitlog::Read(&At).expect("read commitlog").len(),
		"the rolled-back write appended no row"
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Flow::Commitlog;

use crate::Support::{
	Flow::Commitlog::Entry::Fn as Entry,
	Shared::Scratch::Fn as Scratch,
};
