//! # Hosted::Test::Scan::Cache::Collect::CollectUnboundPrunesStaleProcessRecordsAndCountsMetrics: unbound collection prunes stale process records
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect` on an unbound cache MUST report `Bound == false`,
//!   prune stale process records for removed files and directories through
//!   `Process_Pruned`, update `Gc_Runs` and `Gc_Removed`, and make later reads
//!   of removed paths fail.

/// Unbound collection prunes stale process records and reports GC metrics.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanUnboundCollect");

	let File = Root.join("source.txt");

	std::fs::write(&File, "alpha").unwrap();

	let _ = Scan::File::Parsed::<String>("scan-test-unbound", &File, |Text| {
		Text.to_string()
	})
	.expect("parse");

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	std::fs::write(Dir.join("A.txt"), "one").unwrap();

	let _ = Scan::Tree::Directory(&Dir).expect("dir");

	std::fs::remove_file(&File).unwrap();

	std::fs::remove_dir_all(&Dir).unwrap();

	let Report = Scan::Cache::Collect();

	assert!(!Report.Bound);

	assert!(Report.Process_Pruned >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Runs >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= 1);

	assert!(
		Scan::File::Parsed::<String>("scan-test-unbound", &File, |Text| {
			Text.to_string()
		})
		.is_err()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
