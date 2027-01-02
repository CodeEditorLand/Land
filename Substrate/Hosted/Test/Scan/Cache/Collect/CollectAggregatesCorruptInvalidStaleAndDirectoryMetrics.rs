//! # Hosted::Test::Scan::Cache::Collect::CollectAggregatesCorruptInvalidStaleAndDirectoryMetrics: collection aggregates corrupt, invalid, stale and directory metrics
//!
//! ## Contract
//!
//! - One `Scan::Cache::Collect_After_Write` MUST evict two stale parsed rows,
//!   one stale directory manifest, one invalid scan entry and corrupt manager
//!   entries, keep no rows, report no errors, and aggregate `Gc_Removed`
//!   without changing `Gc_Kept` or `Gc_Errors`.

/// One collection pass aggregates corrupt, invalid, stale and directory
/// eviction metrics.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanCombinedCollect");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	let B = Dir.join("B.txt");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	let _ = Scan::File::Parsed::<String>(
		"scan-test-combined-collect",
		&A,
		|Text| Text.to_string(),
	)
	.expect("parsed a");

	let _ = Scan::File::Parsed::<String>(
		"scan-test-combined-collect",
		&B,
		|Text| Text.to_string(),
	)
	.expect("parsed b");

	let _ = Scan::Tree::Directory(&Dir).expect("directory");

	let Manager = Scan::Cache::Persistent().expect("persistent");

	let Invalid_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,
		"invalid-without-separator",
		Scan::Cache::Parsed_Producer,
		"source",
	)
	.expect("invalid key");

	Manager
		.Write(&Invalid_Key, &String::from("invalid"))
		.expect("write invalid");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"foreign-cache",
		"foreign|entry",
		"foreign/1",
		"source",
	)
	.expect("foreign key");

	Manager
		.Write(&Foreign_Key, &String::from("foreign"))
		.expect("write foreign");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	let mut Corrupted = 0usize;

	for Path in &Entries {
		let Text = std::fs::read_to_string(Path).unwrap();

		let Ok(Envelope) = serde_json::from_str::<serde_json::Value>(&Text)
		else {
			continue;
		};

		if Envelope.get("Namespace").and_then(|Each| Each.as_str())
			== Some("foreign-cache")
		{
			std::fs::write(Path, b"{\"Schema\":").unwrap();

			Corrupted += 1;
		}
	}

	assert!(Corrupted >= 1);

	std::fs::write(&A, "alpha-changed").unwrap();

	std::fs::remove_file(&B).unwrap();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert_eq!(Report.File_Evicted, 2);

	assert_eq!(Report.Directory_Evicted, 1);

	assert_eq!(Report.Invalid_Evicted, 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	assert!(Report.Bounds.Corrupt_Removed >= 1);

	let After = Scan::Metrics::Snapshot();

	assert!(After.Gc_Removed.saturating_sub(Before.Gc_Removed) >= 5);

	assert_eq!(After.Gc_Kept, Before.Gc_Kept);

	assert_eq!(After.Gc_Errors, Before.Gc_Errors);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
