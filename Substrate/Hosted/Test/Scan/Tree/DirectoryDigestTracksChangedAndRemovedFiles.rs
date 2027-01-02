//! # Hosted::Test::Scan::Tree::DirectoryDigestTracksChangedAndRemovedFiles:
//! directory digest, manifest and persistence tracking
//!
//! ## Contract
//!
//! - `Scan::Tree::{Directory, Manifest}` MUST equal the canonical sorted
//!   manifest digest (`<relative-path> NUL <file-sha256> LF`) and
//!   `Hosted::Digest::Tree::Directory`; an unchanged tree MUST reuse the
//!   process record and a cold process cache MUST reuse the persisted record
//!   keyed by fingerprint.
//! - Changing or removing a file MUST change the directory digest and manifest,
//!   `Hosted::Digest::Tree::Parse_Manifest` MUST round-trip a removed-file
//!   manifest, and a cold cache MUST recompute the same digest.

/// `Scan::Tree::Directory` tracks changed and removed files, reuses process
/// and persisted records and round-trips the manifest.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanTree");

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("tree");

	std::fs::create_dir_all(Dir.join("Sub")).unwrap();

	std::fs::write(Dir.join("A.txt"), "one").unwrap();

	std::fs::write(Dir.join("Sub").join("B.rs"), "two").unwrap();

	let Expected = |Rows: &[(&str, &str)]| -> (String, u64, Vec<u8>) {
		let mut Sorted = Rows.to_vec();

		Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

		let mut Manifest: Vec<u8> = Vec::new();

		let mut Total = 0u64;

		for (Relative, Content) in Sorted {
			Manifest.extend_from_slice(Relative.as_bytes());

			Manifest.push(0);

			Manifest.extend_from_slice(
				Digest::Bytes::Fn(Content.as_bytes()).as_bytes(),
			);

			Manifest.push(b'\n');

			Total += Content.len() as u64;
		}

		(Digest::Bytes::Fn(&Manifest), Total, Manifest)
	};

	let (First, First_Bytes) = Scan::Tree::Directory(&Dir).expect("directory");

	let (Expected_SHA, Expected_Bytes, Expected_Manifest) =
		Expected(&[("A.txt", "one"), ("Sub/B.rs", "two")]);

	assert_eq!(First, Expected_SHA);

	assert_eq!(First_Bytes, Expected_Bytes);

	assert_eq!(
		Scan::Tree::Manifest(&Dir).expect("manifest"),
		Expected_Manifest
	);

	assert_eq!(
		Digest::Tree::Directory(&Dir).expect("tree facade"),
		(Expected_SHA.clone(), Expected_Bytes)
	);

	// The unchanged tree reuses the cached directory record.
	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("cached directory"),
		(Expected_SHA.clone(), Expected_Bytes)
	);

	// Dropping the process cache still reuses the persisted directory record
	// keyed by the directory fingerprint.
	let Before_Persistent = Scan::Metrics::Snapshot().Directory_Persisted_Hits;

	Scan::Cache::Clear();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("persisted directory"),
		(Expected_SHA.clone(), Expected_Bytes)
	);

	assert!(
		Scan::Metrics::Snapshot().Directory_Persisted_Hits > Before_Persistent
	);

	// Changing one file changes only its row and the directory digest.
	std::fs::write(Dir.join("A.txt"), "one-plus").unwrap();

	let (Changed, _) = Scan::Tree::Directory(&Dir).expect("changed directory");

	let (Changed_Expected, _, Changed_Manifest) =
		Expected(&[("A.txt", "one-plus"), ("Sub/B.rs", "two")]);

	assert_eq!(Changed, Changed_Expected);

	assert_ne!(Changed, Expected_SHA);

	assert_eq!(
		Scan::Tree::Manifest(&Dir).expect("changed manifest"),
		Changed_Manifest
	);

	// Removing a file removes its row and changes the directory digest.
	std::fs::remove_file(Dir.join("Sub").join("B.rs")).unwrap();

	let (Removed, Removed_Bytes) =
		Scan::Tree::Directory(&Dir).expect("removed directory");

	let (Removed_Expected, Removed_Expected_Bytes, Removed_Manifest) =
		Expected(&[("A.txt", "one-plus")]);

	assert_eq!(Removed, Removed_Expected);

	assert_eq!(Removed_Bytes, Removed_Expected_Bytes);

	assert_eq!(
		Digest::Tree::Parse_Manifest(&Removed_Manifest)
			.expect("parse manifest"),
		vec![(String::from("A.txt"), Digest::Bytes::Fn(b"one-plus"))]
	);

	// A cold cache recomputes the identical digest.
	Scan::Cache::Clear();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("cold directory"),
		(Removed_Expected.clone(), Removed_Expected_Bytes)
	);

	let _ = Scan::File::Digest(&Dir.join("A.txt")).expect("file digest");

	let (Files, Directories, _) = Scan::Cache::Counts();

	assert!(Files >= 1);

	assert!(Directories >= 1);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
