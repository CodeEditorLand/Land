//! # Hosted::Test::Scan::Cache::Collect::CollectCountsExpiredManagerEntriesInGcMetrics: collection counts expired manager entries in GC metrics
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect` MUST count expired manager entries in
//!   `Bounds.Expired`, remove them with `Gc_Removed` growth while leaving file,
//!   directory and invalid evictions and `Gc_Kept` and `Gc_Errors` unchanged,
//!   and a subsequent parse MUST recompute.

/// Expired manager entries are removed and reported in GC metrics.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanExpiredManager");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let _ = Scan::File::Parsed::<String>(
		"scan-test-expired-manager",
		&File,
		|Text| Text.to_string(),
	)
	.expect("parsed");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	let mut Aged = 0usize;

	for Path in &Entries {
		let Text = std::fs::read_to_string(Path).unwrap();

		let Ok(mut Envelope) = serde_json::from_str::<serde_json::Value>(&Text)
		else {
			continue;
		};

		if Envelope.get("Namespace").and_then(|Each| Each.as_str())
			!= Some(Scan::Cache::Namespace)
		{
			continue;
		}

		Envelope["Updated"] = serde_json::json!(0);

		std::fs::write(Path, serde_json::to_string(&Envelope).unwrap())
			.unwrap();

		Aged += 1;
	}

	assert!(Aged >= 1);

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect();

	assert!(Report.Bound);

	assert!(Report.Bounds.Expired >= 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Directory_Evicted, 0);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	let After = Scan::Metrics::Snapshot();

	assert!(After.Gc_Removed > Before.Gc_Removed);

	assert_eq!(After.Gc_Kept, Before.Gc_Kept);

	assert_eq!(After.Gc_Errors, Before.Gc_Errors);

	Scan::Cache::Clear();

	let Recomputed = Scan::File::Parsed::<String>(
		"scan-test-expired-manager",
		&File,
		|_| String::from("expired-recomputed"),
	)
	.expect("recomputed");

	assert_eq!(&*Recomputed, "expired-recomputed");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
