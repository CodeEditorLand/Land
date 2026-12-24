//! # LibraryStore::Test::View::refresh_computes_a_snapshot_and_refuses_unknown_reads: refresh computes a snapshot and refuses unknown reads
//!
//! ## Contract
//!
//! - `Fn` pins the `refresh_computes_a_snapshot_and_refuses_unknown_reads` case as authored.

use std::path::PathBuf;
use LibraryStore::Build::Migration;
use LibraryStore::Projection::View;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::View::Row::Fn as Row;

#[test]
fn Fn() {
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

	let Snapshot = View::Refresh::Fn(&At, "Store/HostEntries").expect("refresh");

	assert_eq!(Snapshot.ID, "Store/HostEntries");

	assert_eq!(Snapshot.Reads.len(), 1);

	assert_eq!(Snapshot.Reads[0].0, "Host_Entry");

	assert_eq!(Snapshot.Digest.len(), 64);

	let Refreshed = View::Refresh_For::Fn(&At, &["Host_Entry".to_string()])
		.expect("refresh for");

	assert_eq!(Refreshed.len(), 1);

	assert_eq!(Refreshed[0].ID, "Store/HostEntries");

	let Err(Why) = View::Refresh::Fn(&At, "Store/Bogus") else {
		panic!("an unknown read must be refused");
	};

	assert!(Why.contains("NotATable"), "names the read: {Why}");

	let _ = std::fs::remove_file(&At);
}
