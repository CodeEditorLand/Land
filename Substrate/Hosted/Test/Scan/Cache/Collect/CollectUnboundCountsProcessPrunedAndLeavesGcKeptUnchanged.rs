//! # Hosted::Test::Scan::Cache::Collect::CollectUnboundCountsProcessPrunedAndLeavesGcKeptUnchanged: unbound collection counts pruned records and keeps GC kept unchanged
//!
//! ## Contract
//!
//! - Unbound `Scan::Cache::Collect` MUST prune stale process records
//!   (`Process_Pruned >= 5`), count exactly the pruned records in the
//!   `Gc_Removed` delta, keep zero rows, report no errors, and leave `Gc_Kept`
//!   and `Gc_Errors` unchanged.

/// Unbound collection counts pruned process records in GC metrics without
/// touching kept or error counters.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanUnboundMetrics");

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	let B = Dir.join("B.txt");

	std::fs::write(&A, "one").unwrap();

	std::fs::write(&B, "two").unwrap();

	let _ =
		Scan::File::Parsed::<String>("scan-test-unbound-metrics", &A, |Text| {
			Text.to_string()
		})
		.expect("parsed a");

	let _ =
		Scan::File::Parsed::<String>("scan-test-unbound-metrics", &B, |Text| {
			Text.to_string()
		})
		.expect("parsed b");

	let _ = Scan::Tree::Directory(&Dir).expect("directory");

	std::fs::write(&A, "one-plus").unwrap();

	std::fs::remove_file(&B).unwrap();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect();

	assert!(!Report.Bound);

	assert!(Report.Process_Pruned >= 5);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	let After = Scan::Metrics::Snapshot();

	assert_eq!(
		After.Gc_Removed.saturating_sub(Before.Gc_Removed),
		Report.Process_Pruned as u64
	);

	assert_eq!(After.Gc_Kept, Before.Gc_Kept);

	assert_eq!(After.Gc_Errors, Before.Gc_Errors);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
