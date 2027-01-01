//! # LibraryStore::Test::Commitlog::snapshot_matches_table_reads: one snapshot answers like the table
//!
//! ## Contract
//!
//! - `Family::Snapshot::Digest` MUST equal `Family::Table_Digest` for the same
//!   family, and `Stored_Digest` MUST equal `Family::Stored_Digest`.
//! - `Family::Snapshot::Count` and `Keys` MUST equal the decoded row count and
//!   keys; `Count_Rows`, `Read_Keys` and `Read_Row` MUST answer the same rows
//!   without decoding the whole table.
//! - An unknown family name MUST be refused by the snapshot.

#[test]
fn Fn() {

	let At = Scratch("family-snapshot");

	let First = Entry();

	let Second = LibraryStore::Interface::Host::Declaration::Entry::Type {
		From:"c".to_string(),

		Host:"Tauri".to_string(),

		Mode:"Disk".to_string(),

		To:"d".to_string(),
	};

	LibraryStore::Interface::Host::Declaration::Entry::Write(
		&At,

		&[First.clone(), Second.clone()],
	)
	.expect("write host entries");

	let Descriptor =
		LibraryStore::Interface::Host::Declaration::Entry::Descriptor();

	let Table = Descriptor.Table;

	let Snapshot =
		LibraryStore::Foundation::Family::Snapshot::Fn(&At).expect("snapshot");

	let Rows = LibraryStore::Interface::Host::Declaration::Entry::Read(&At)
		.expect("read host entries");

	assert_eq!(Rows.len(), 2);

	assert_eq!(
		Snapshot.Digest("Host_Entry").expect("snapshot digest"),

		LibraryStore::Foundation::Family::Table_Digest::Fn(&At, "Host_Entry")
			.expect("table digest"),

		"the snapshot streams the same canonical digest"
	);

	assert_eq!(
		Snapshot.Count("Host_Entry").expect("snapshot count"),

		Rows.len(),

		"the snapshot counts stored rows without decoding"
	);

	let Keys:Vec<String> = Rows.iter().map(|Each| Each.Key()).collect();

	assert_eq!(
		Snapshot.Keys("Host_Entry").expect("snapshot keys"),

		Keys,

		"the snapshot lists stored keys in key order"
	);

	assert_eq!(
		LibraryStore::Foundation::Family::Count_Rows::Fn(&At, Table)
			.expect("count rows"),

		Rows.len()
	);

	assert_eq!(
		LibraryStore::Foundation::Family::Read_Keys::Fn(&At, Table)
			.expect("read keys"),

		Keys
	);

	for Each in &Rows {
		let Key = Each.Key();

		let Found = LibraryStore::Foundation::Family::Read_Row::Fn::<
			LibraryStore::Interface::Host::Declaration::Entry::Type,

		>(&At, Table, &Key)
		.expect("read one row")
		.expect("row exists");

		assert_eq!(&Found, Each, "one key reads the same typed row");
	}

	assert!(
		LibraryStore::Foundation::Family::Read_Row::Fn::<
			LibraryStore::Interface::Host::Declaration::Entry::Type,

		>(&At, Table, "Tauri/absent")
		.expect("read absent row")
		.is_none()
	);

	let Projection = Descriptor
		.Projection()
		.unwrap_or_else(|| String::from("Host_Entry"));

	assert_eq!(
		Snapshot
			.Stored_Digest(&Projection)
			.expect("snapshot stored digest"),

		LibraryStore::Foundation::Family::Stored_Digest::Fn(&At, &Projection)
			.expect("stored digest"),

		"the snapshot reads the same stored digest"
	);

	assert!(
		Snapshot.Digest("Absent_Family").is_err(),

		"an unknown family is refused"
	);

	let _ = std::fs::remove_file(&At);
}

use crate::Support::{
	Flow::Commitlog::Entry::Fn as Entry,
	Shared::Scratch::Fn as Scratch,
};
