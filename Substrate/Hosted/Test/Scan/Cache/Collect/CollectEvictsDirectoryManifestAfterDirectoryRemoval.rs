//! # Hosted::Test::Scan::Cache::Collect::CollectEvictsDirectoryManifestAfterDirectoryRemoval: collection evicts directory manifest after removal
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect_After_Write` MUST evict the directory manifest after
//!   its directory is removed, prune the stale process record, leave no file or
//!   invalid evictions, keep zero rows and report no errors;
//!   `Scan::Tree::{Directory, Manifest}` MUST fail afterwards.

/// Removing a directory makes collection evict its manifest and prune its
/// process record.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanDirectoryRemoval");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	std::fs::write(Dir.join("A.txt"), "alpha").unwrap();

	let _ = Scan::Tree::Directory(&Dir).expect("directory");

	std::fs::remove_dir_all(&Dir).unwrap();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Directory_Evicted >= 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	assert!(Report.Process_Pruned >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed > Before.Gc_Removed);

	assert!(Scan::Tree::Directory(&Dir).is_err());

	assert!(Scan::Tree::Manifest(&Dir).is_err());

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
