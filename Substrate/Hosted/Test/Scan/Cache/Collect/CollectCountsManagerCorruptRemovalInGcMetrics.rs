//! # Hosted::Test::Scan::Cache::Collect::CollectCountsManagerCorruptRemovalInGcMetrics: manager corrupt removal counted once in GC metrics
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect` MUST count corrupt manager-entry removal in
//!   `Bounds.Corrupt_Removed` and the `Gc_Removed` delta with no file or
//!   directory evictions and no errors, and a second pass MUST NOT count the
//!   same cumulative manager removal again in `Gc_Removed` or `Gc_Kept`.

/// Manager corrupt entries are removed and counted once in GC metrics.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanManagerGc");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("source.txt");

	std::fs::write(&File, "alpha").unwrap();

	let _ =
		Scan::File::Parsed::<String>("scan-test-manager-gc", &File, |Text| {
			Text.to_string()
		})
		.expect("parse");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(!Entries.is_empty());

	for Path in &Entries {
		std::fs::write(Path, b"{\"Schema\":").unwrap();
	}

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect();

	assert!(Report.Bound);

	assert!(Report.Bounds.Corrupt_Removed >= 1);

	assert!(Report.File_Evicted == 0);

	assert!(Report.Directory_Evicted == 0);

	assert!(Report.Errors == 0);

	let After = Scan::Metrics::Snapshot();

	assert!(After.Gc_Removed.saturating_sub(Before.Gc_Removed) >= 1);

	assert!(After.Gc_Runs > Before.Gc_Runs);

	assert!(After.Gc_Errors == Before.Gc_Errors);

	// The manager snapshot is cumulative, but the GC delta must not count
	// the same manager removal again on a later collection pass.
	let Second = Scan::Cache::Collect();

	assert!(Second.Bounds.Corrupt_Removed >= 1);

	assert!(Second.Errors == 0);

	let After_Second = Scan::Metrics::Snapshot();

	assert_eq!(After_Second.Gc_Removed, After.Gc_Removed);

	assert_eq!(After_Second.Gc_Kept, After.Gc_Kept);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
