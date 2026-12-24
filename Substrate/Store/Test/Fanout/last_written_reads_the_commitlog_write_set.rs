//! # LibraryStore::Test::Fanout::last_written_reads_the_commitlog_write_set: last written reads the commitlog write set
//!
//! ## Contract
//!
//! - `Fn` pins the `last_written_reads_the_commitlog_write_set` case as authored.

use std::path::PathBuf;
use LibraryStore::Flow::Fanout;
use LibraryStore::Flow::Hook;
use LibraryStore::Projection::View;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let At = Scratch("last");

	LibraryStore::Interface::Host::Declaration::Entry::Write(
		&At,
		&[LibraryStore::Interface::Host::Declaration::Entry::Type {
			From:"a".to_string(),
			Host:"Tauri".to_string(),
			Mode:"Disk".to_string(),
			To:"b".to_string(),
		}],
	)
	.expect("write host entry");

	let Table = Fanout::Last_Written::Fn(&At).expect("last written");

	assert_eq!(Table, vec!["Host_Entry"]);

	let Fan = Fanout::Last::Fn(&At).expect("last fanout");

	assert_eq!(Fan.Table, vec!["Host_Entry"]);

	let _ = std::fs::remove_file(&At);
}
