//! # LibraryStore::Test::Stream::since_walks_commits_and_resumes_from_a_cursor: since walks commits and resumes from a cursor
//!
//! ## Contract
//!
//! - `Fn` pins the `since_walks_commits_and_resumes_from_a_cursor` case as authored.

#[test]
fn Fn() {
	let At = Scratch("since");

	assert_eq!(Stream::Cursor::Fn(&At).expect("cursor"), 0);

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

	let Cursor = Stream::Cursor::Fn(&At).expect("cursor");

	assert!(Cursor > 0);

	let Steps = Stream::Since::Fn(&At, 0).expect("since");

	assert!(!Steps.is_empty());

	let Last = Steps.last().expect("last step");

	assert_eq!(Last.Table, vec!["Host_Entry"]);

	assert!(Stream::Since::Fn(&At, Cursor).expect("since cursor").is_empty());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Stream;
use crate::Support::Shared::Scratch::Fn as Scratch;
