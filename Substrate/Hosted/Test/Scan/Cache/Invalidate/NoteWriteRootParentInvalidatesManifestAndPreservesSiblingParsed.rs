//! # Hosted::Test::Scan::Cache::Invalidate::NoteWriteRootParentInvalidatesManifestAndPreservesSiblingParsed: note-write root parent invalidates manifest and preserves sibling parsed rows
//!
//! ## Contract
//!
//! - `Scan::Cache::Note_Write` for a file directly under the workspace root
//!   MUST evict the written file's parsed row and the root directory manifest
//!   row (counting misses) while preserving sibling parsed rows in process and
//!   persistent cache.

/// Writing a root-level file evicts the root manifest and the written row but
/// preserves siblings.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanRootNoteWrite");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Written = Root.join("written.json");

	let Sibling = Root.join("sibling.json");

	std::fs::write(&Written, "written").unwrap();

	std::fs::write(&Sibling, "sibling").unwrap();

	let First_Written =
		Scan::File::Parsed::<String>("scan-test-root-note", &Written, |Text| {
			Text.to_string()
		})
		.expect("written");

	assert_eq!(&*First_Written, "written");

	let First_Sibling =
		Scan::File::Parsed::<String>("scan-test-root-note", &Sibling, |Text| {
			Text.to_string()
		})
		.expect("sibling");

	assert_eq!(&*First_Sibling, "sibling");

	let (Digest, _) = Scan::Tree::Directory(&Root).expect("root directory");

	assert!(Scan::Cache::Note_Write(&Root, &[Written.clone()]) >= 1);

	let Kept_Sibling =
		Scan::File::Parsed::<String>("scan-test-root-note", &Sibling, |_| {
			panic!("sibling parsed row must survive root parent invalidation")
		})
		.expect("kept sibling");

	assert_eq!(&*Kept_Sibling, "sibling");

	let Before_Tree = Scan::Metrics::Snapshot();

	let (After_Digest, _) =
		Scan::Tree::Directory(&Root).expect("recomputed root directory");

	assert_eq!(After_Digest, Digest);

	let After_Tree = Scan::Metrics::Snapshot();

	assert!(After_Tree.Directory_Misses > Before_Tree.Directory_Misses);

	assert!(
		After_Tree.Directory_Persisted_Misses
			> Before_Tree.Directory_Persisted_Misses
	);

	let Reparsed =
		Scan::File::Parsed::<String>("scan-test-root-note", &Written, |_| {
			String::from("written-rewritten")
		})
		.expect("reparsed written");

	assert_eq!(&*Reparsed, "written-rewritten");

	Scan::Cache::Clear();

	let Hit_Sibling =
		Scan::File::Parsed::<String>("scan-test-root-note", &Sibling, |_| {
			panic!("sibling persistent parsed row must survive")
		})
		.expect("hit sibling");

	assert_eq!(&*Hit_Sibling, "sibling");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
