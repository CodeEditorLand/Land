//! # Hosted::Test::Scan::Cache::Integrity::CacheIntegrityHealsTruncatedAndForeignEntriesAndCollectsMetrics: truncated and foreign entries heal and collect metrics
//!
//! ## Contract
//!
//! - Truncated and foreign-schema persisted entries MUST be treated as corrupt
//!   misses, so parsed rows and the directory manifest heal on read with an
//!   identical directory digest.
//! - `Scan::Cache::Collect_After_Write` MUST remove corrupt slots
//!   (`Bounds.Corrupt_Removed >= 1`), keep valid rows, report GC metrics and
//!   metric line fields, and evict stale parsed and directory rows for a
//!   modified file.

/// Truncated and foreign persisted entries heal on read, and collection
/// removes corrupt and stale rows with metrics.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanIntegrity");

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Generated");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.rs");

	let B = Dir.join("B.rs");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	let _ = Scan::File::Parsed::<String>("scan-test-integrity", &A, |Text| {
		Text.to_string()
	})
	.expect("a");

	let _ = Scan::File::Parsed::<String>("scan-test-integrity", &B, |Text| {
		Text.to_string()
	})
	.expect("b");

	let (Digest_A, _) = Scan::Tree::Directory(&Dir).expect("directory");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(Entries.len() >= 3);

	// Truncated and foreign-schema entries are both corrupt misses; corrupt
	// every slot so parsed rows and the directory manifest must all heal.
	for (Index, Path) in Entries.iter().enumerate() {
		if Index % 2 == 0 {
			std::fs::write(Path, b"{\"Schema\":").unwrap();
		} else {
			std::fs::write(Path, b"{\"Schema\":\"foreign/1\",\"Namespace\":\"collector-scan\",\"Name\":\"foreign\",\"Producer\":\"x\",\"Source\":\"x\",\"Payload\":null}").unwrap();
		}
	}

	Scan::Cache::Clear();

	let Healed_A =
		Scan::File::Parsed::<String>("scan-test-integrity", &A, |Text| {
			Text.to_string()
		})
		.expect("healed a");

	assert_eq!(&*Healed_A, "alpha");

	let Healed_B =
		Scan::File::Parsed::<String>("scan-test-integrity", &B, |Text| {
			Text.to_string()
		})
		.expect("healed b");

	assert_eq!(&*Healed_B, "beta");

	let (After_Digest, _) = Scan::Tree::Directory(&Dir).expect("after heal");

	assert_eq!(After_Digest, Digest_A);

	// Corrupt one persisted slot again so collection removes a corrupt record.
	std::fs::write(&Entries[0], b"{\"Schema\":\"foreign/2\"}").unwrap();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Bounds.Corrupt_Removed >= 1);

	assert!(Report.Kept >= 1);

	let Metrics = Scan::Metrics::Snapshot();

	assert!(Metrics.Gc_Runs >= 1);

	assert!(Metrics.Gc_Kept >= 1);

	assert!(Metrics.Line().contains("gc_runs="));

	assert!(Metrics.Line().contains("gc_removed="));

	// Modified file: Collect_After_Write evicts stale parsed and directory
	// rows.
	std::fs::write(&A, "alpha-plus").unwrap();

	let After = Scan::Cache::Collect_After_Write(&Root);

	assert!(After.File_Evicted >= 1);

	assert!(After.Directory_Evicted >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= 2);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
