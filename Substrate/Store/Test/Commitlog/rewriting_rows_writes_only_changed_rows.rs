//! # LibraryStore::Test::Commitlog::rewriting_rows_writes_only_changed_rows: an identical rewrite writes no row
//!
//! ## Contract
//!
//! - Writing the same rows twice returns the number of changed rows (`0` on the
//!   second write) and leaves the canonical table digest unchanged.
//! - Replacing one row of two writes only that row; removing a row deletes it
//!   without inserting anything.
//! - The commitlog write set still records the full logical replacement
//!   (`Added` lists every incoming key, `Removed` lists the stale keys) and
//!   every committed write still appends one commitlog row.

#[test]
fn Fn() {

	let At = Scratch("incremental-rows");

	let First = Entry();

	let Second = LibraryStore::Interface::Host::Declaration::Entry::Type {
		From:"c".to_string(),

		Host:"Tauri".to_string(),

		Mode:"Disk".to_string(),

		To:"d".to_string(),
	};

	let Write =
		|Rows:&[LibraryStore::Interface::Host::Declaration::Entry::Type]| {
			LibraryStore::Interface::Host::Declaration::Entry::Write(&At, Rows)
				.expect("write host entry")
		};

	let Digest = || {
		LibraryStore::Foundation::Family::Table_Digest::Fn(&At, "Host_Entry")
			.expect("digest host entry")
	};

	assert_eq!(Write(&[First.clone(), Second.clone()]), 2);

	let Initial = Digest();

	assert_eq!(
		Write(&[First.clone(), Second.clone()]),

		0,

		"identical rows are not rewritten"
	);

	assert_eq!(
		Digest(),

		Initial,

		"an identical rewrite keeps the canonical digest"
	);

	let Mutated = LibraryStore::Interface::Host::Declaration::Entry::Type {
		To:"z".to_string(),

		..Second.clone()
	};

	assert_eq!(
		Write(&[First.clone(), Mutated.clone()]),

		1,

		"only the changed row is inserted"
	);

	assert_ne!(Digest(), Initial, "a changed row changes the canonical digest");

	let Rows = LibraryStore::Interface::Host::Declaration::Entry::Read(&At)
		.expect("read host entries");

	assert_eq!(Rows.len(), 2);

	assert!(Rows.contains(&Mutated));

	assert_eq!(Write(&[First.clone()]), 0, "removing a row inserts nothing");

	let Rows = LibraryStore::Interface::Host::Declaration::Entry::Read(&At)
		.expect("read host entries");

	assert_eq!(Rows, vec![First]);

	let Log = Commitlog::Read(&At).expect("read commitlog");

	assert_eq!(Log.len(), 4, "every committed write appends one row");

	let Last = Log.last().expect("commitlog row");

	let Changes = LibraryStore::Flow::Fanout::Changes_Of::Fn(&Last.Writes);

	let Host = Changes
		.iter()
		.find(|Each| Each.Table == "Host_Entry")
		.expect("host entry change");

	assert_eq!(Host.Added, vec!["Tauri/a".to_string()]);

	assert_eq!(Host.Removed, vec!["Tauri/c".to_string()]);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::Flow::Commitlog;

use crate::Support::{
	Flow::Commitlog::Entry::Fn as Entry,
	Shared::Scratch::Fn as Scratch,
};
