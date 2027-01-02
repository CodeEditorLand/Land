//! # Hosted::Test::Scan::Tree::EmptyDirectoryDigestsEmptyBytesWhileEmptyGlobIsEmpty: empty directory digest and empty glob semantics
//!
//! ## Contract
//!
//! - An empty directory MUST digest empty bytes with an empty manifest and zero
//!   byte count, while `Scan::Tree::Glob` MUST report `(String::new(), 0)` for
//!   no matches.
//! - `Scan::Tree::{Directory, Manifest}` MUST refuse a file path or missing
//!   path through `Result` (naming a missing path), and `Scan::File::{Digest,
//!   Text, Parsed}` MUST refuse a directory path; an empty file MUST have empty
//!   text, parsed length 0 and the empty-bytes digest.

/// An empty directory digests empty bytes, empty globs report empty strings,
/// and file/directory path mismatches refuse through `Result`.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanEmpty");

	let Empty = Root.join("Empty");

	std::fs::create_dir_all(&Empty).unwrap();

	let (SHA, Bytes) = Scan::Tree::Directory(&Empty).expect("empty directory");

	assert_eq!(SHA, Digest::Bytes::Fn(b""));

	assert_eq!(Bytes, 0);

	assert_eq!(
		Scan::Tree::Manifest(&Empty).expect("empty manifest"),
		Vec::<u8>::new()
	);

	assert_eq!(
		Scan::Tree::Glob(&Empty, "**/*").expect("empty glob"),
		(String::new(), 0)
	);

	let File = Root.join("File.txt");

	std::fs::write(&File, "x").unwrap();

	assert!(Scan::Tree::Directory(&File).is_err());

	let Missing_Directory = Scan::Tree::Directory(&Root.join("Missing"));

	assert!(matches!(&Missing_Directory, Err(Why) if Why.contains("Missing")));

	let Missing_Manifest = Scan::Tree::Manifest(&Root.join("Missing"));

	assert!(matches!(&Missing_Manifest, Err(Why) if Why.contains("Missing")));

	assert!(Scan::File::Digest(&Empty).is_err());

	assert!(Scan::File::Text(&Empty).is_err());

	assert!(
		Scan::File::Parsed::<String>("scan-test-dir-error", &Empty, |_| {
			panic!("a directory path must fail before parsing")
		})
		.is_err()
	);

	let Empty_File = Root.join("Empty.txt");

	std::fs::write(&Empty_File, b"").unwrap();

	assert_eq!(&*Scan::File::Text(&Empty_File).expect("empty text"), "");

	let Empty_Parsed = Scan::File::Parsed::<usize>(
		"scan-test-empty-file",
		&Empty_File,
		|Text| Text.len(),
	)
	.expect("empty parsed");

	assert_eq!(*Empty_Parsed, 0);

	let (Empty_SHA, Empty_Bytes) =
		Scan::File::Digest(&Empty_File).expect("empty file digest");

	assert_eq!(Empty_SHA, Digest::Bytes::Fn(b""));

	assert_eq!(Empty_Bytes, 0);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
