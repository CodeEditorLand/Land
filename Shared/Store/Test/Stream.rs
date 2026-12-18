//! # Store::Stream test: the commitlog feed resumes from a cursor

use std::path::PathBuf;

use Store::Stream;

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"land-store-stream-{Name}-{}.redb",
		std::process::id()
	));

	let _ = std::fs::remove_file(&At);

	At
}

#[test]
fn since_walks_commits_and_resumes_from_a_cursor() {
	let At = Scratch("since");

	assert_eq!(Stream::Cursor(&At).expect("cursor"), 0);

	Store::HostEntry::Write(
		&At,
		&[Store::HostEntry::Type {
			Host:"Tauri".to_string(),
			From:"a".to_string(),
			To:"b".to_string(),
			Mode:"Disk".to_string(),
		}],
	)
	.expect("write host entry");

	let Cursor = Stream::Cursor(&At).expect("cursor");

	assert!(Cursor > 0);

	let Steps = Stream::Since(&At, 0).expect("since");

	assert!(!Steps.is_empty());

	let Last = Steps.last().expect("last step");

	assert_eq!(Last.Tables, vec!["Host_Entry"]);

	assert!(Stream::Since(&At, Cursor).expect("since cursor").is_empty());

	let _ = std::fs::remove_file(&At);
}
