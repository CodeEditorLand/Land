//! # Hosted::Test::Scan::Cache::Collect::CollectUnboundPrunesStaleDirectoryProcessRecord: unbound collection prunes stale directory process records
//!
//! ## Contract
//!
//! - Unbound `Scan::Cache::Collect` MUST prune stale file and directory process
//!   records (`Process_Pruned >= 2`, zero directory rows) and report GC
//!   metrics; the bound pass MUST prune process records and evict the stale
//!   persistent directory manifest in one collection with no errors.

/// Collection prunes stale directory process records and evicts stale
/// persisted manifests.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanStaleDirectory");

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "one").unwrap();

	let (First, _) = Scan::Tree::Directory(&Dir).expect("first directory");

	let (Files, Directories, _) = Scan::Cache::Counts();

	assert!(Files >= 1);

	assert!(Directories >= 1);

	std::fs::write(&A, "two-plus").unwrap();

	let Report = Scan::Cache::Collect();

	assert!(!Report.Bound);

	assert!(Report.Process_Pruned >= 2);

	assert_eq!(Scan::Cache::Counts().1, 0);

	assert!(Scan::Metrics::Snapshot().Gc_Runs >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= 2);

	let (Second, _) = Scan::Tree::Directory(&Dir).expect("second directory");

	assert_ne!(Second, First);

	// The bound path prunes the stale process records and evicts the stale
	// persistent directory manifest in one collection pass.
	Scan::Cache::Bind(&Root);

	Scan::Cache::Clear();

	let _ = Scan::Tree::Directory(&Dir).expect("bound directory");

	std::fs::write(&A, "three").unwrap();

	let Bound_Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Bound_Report.Bound);

	assert!(Bound_Report.Process_Pruned >= 2);

	assert!(Bound_Report.Directory_Evicted >= 1);

	assert_eq!(Bound_Report.Errors, 0);

	assert_eq!(Scan::Cache::Counts().1, 0);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
