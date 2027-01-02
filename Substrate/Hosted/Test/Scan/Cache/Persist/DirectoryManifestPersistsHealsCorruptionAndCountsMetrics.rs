//! # Hosted::Test::Scan::Cache::Persist::DirectoryManifestPersistsHealsCorruptionAndCountsMetrics: directory manifest persistence, corruption healing and metrics
//!
//! ## Contract
//!
//! - `Scan::Tree::{Directory, Manifest}` MUST count first-read misses and
//!   writes, process hits, persisted hits after a clear, and heal a corrupted
//!   persisted envelope with persistent miss and write metrics while keeping
//!   the same manifest.
//! - Exact-path directory invalidation MUST evict only the directory row so
//!   parsed rows inside the directory survive, and collection MUST keep rows
//!   with no errors.

/// Directory manifests persist, heal corruption and count directory and
/// persisted metrics.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanDirectoryMetrics");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(Dir.join("B.txt"), "beta").unwrap();

	let Before_First = Scan::Metrics::Snapshot();

	let (SHA, Bytes) = Scan::Tree::Directory(&Dir).expect("first directory");

	let After_First = Scan::Metrics::Snapshot();

	assert!(After_First.Directory_Misses > Before_First.Directory_Misses);

	assert!(After_First.Directory_Writes > Before_First.Directory_Writes);

	let Manifest = Scan::Tree::Manifest(&Dir).expect("manifest");

	let Before_Hit = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("cached directory"),
		(SHA.clone(), Bytes)
	);

	assert!(
		Scan::Metrics::Snapshot().Directory_Hits > Before_Hit.Directory_Hits
	);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("cached manifest"), Manifest);

	// Cold process cache still serves the persisted directory manifest.
	Scan::Cache::Clear();

	let Before_Persist = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("persisted directory"),
		(SHA.clone(), Bytes)
	);

	assert!(
		Scan::Metrics::Snapshot().Directory_Persisted_Hits
			> Before_Persist.Directory_Persisted_Hits
	);

	assert_eq!(
		Scan::Tree::Manifest(&Dir).expect("persisted manifest"),
		Manifest
	);

	// Corrupt the persisted directory envelope: the next cold read recomputes,
	// heals the record, and reports persistent miss/write metrics.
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

	Scan::Cache::Clear();

	let Before_Heal = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("healed directory"),
		(SHA.clone(), Bytes)
	);

	let After_Heal = Scan::Metrics::Snapshot();

	assert!(
		After_Heal.Directory_Persisted_Misses
			> Before_Heal.Directory_Persisted_Misses
	);

	assert!(After_Heal.Directory_Writes > Before_Heal.Directory_Writes);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("healed manifest"), Manifest);

	Scan::Cache::Clear();

	let Before_Healed_Hit = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("healed persisted directory"),
		(SHA.clone(), Bytes)
	);

	assert!(
		Scan::Metrics::Snapshot().Directory_Persisted_Hits
			> Before_Healed_Hit.Directory_Persisted_Hits
	);

	// Exact-path directory invalidation evicts the directory row only; parsed
	// rows for files inside the directory survive and are reused.
	let Parsed_A =
		Scan::File::Parsed::<String>("scan-test-dir-metrics", &A, |Text| {
			Text.to_string()
		})
		.expect("parsed a");

	assert_eq!(&*Parsed_A, "alpha");

	assert!(Scan::Cache::Invalidate_Path(&Dir) >= 1);

	let Before_Recompute = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("recomputed directory"),
		(SHA.clone(), Bytes)
	);

	let After_Recompute = Scan::Metrics::Snapshot();

	assert!(
		After_Recompute.Directory_Misses > Before_Recompute.Directory_Misses
	);

	assert!(
		After_Recompute.Directory_Persisted_Misses
			> Before_Recompute.Directory_Persisted_Misses
	);

	let Kept_A =
		Scan::File::Parsed::<String>("scan-test-dir-metrics", &A, |_| {
			panic!(
				"parsed row inside a directory must survive exact-path invalidation"
			)
		})
		.expect("kept parsed a");

	assert_eq!(&*Kept_A, "alpha");

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Kept >= 2);

	assert_eq!(Report.Errors, 0);

	assert_eq!(Scan::Metrics::Snapshot().Gc_Errors, 0);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
