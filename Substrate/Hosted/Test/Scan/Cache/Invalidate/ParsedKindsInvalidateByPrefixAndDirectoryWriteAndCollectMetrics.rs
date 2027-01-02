//! Hosted::Test::Scan::Cache::Invalidate::ParsedKindsInvalidateByPrefixAndDirectoryWriteAndCollectMetrics: prefix, note-write and collection invalidation metrics
//!
//! ## Contract
//!
//! - `Scan::Cache::Note_Write` MUST evict the written file's parsed rows and
//!   its immediate parent directory manifest row so both re-run and count
//!   misses; `Invalidate_Prefix` MUST drop every parsed kind and directory
//!   row below the prefix (returning zero for a missing prefix) without
//!   evicting a component-boundary sibling whose path only shares a string
//!   prefix.
//! - Collection after changing and removing files MUST evict stale parsed and
//!   directory rows, keep untouched rows, report zero errors and GC metrics,
//!   and leave kept parsed rows reusable from the persistent cache.

/// Note-write, prefix invalidation and collection drop the expected parsed
/// and directory rows while preserving component-boundary siblings.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanPrefixGc");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Packages");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("a.json");

	let B = Dir.join("b.json");

	let C = Dir.join("c.json");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	std::fs::write(&C, "gamma").unwrap();

	let First_A = Scan::File::Parsed::<String>(
		"contribution-manifest-json",
		&A,
		|Text| Text.to_string(),
	)
	.expect("a");

	assert_eq!(&*First_A, "alpha");

	let First_B =
		Scan::File::Parsed::<String>("watch-root-package-json", &B, |Text| {
			Text.to_string()
		})
		.expect("b");

	assert_eq!(&*First_B, "beta");

	let First_C = Scan::File::Parsed::<String>(
		"extension-browser-manifest-json",
		&C,
		|Text| Text.to_string(),
	)
	.expect("c");

	assert_eq!(&*First_C, "gamma");

	let Sibling = Root.join("Packages2");

	std::fs::create_dir_all(&Sibling).unwrap();

	let S = Sibling.join("s.json");

	std::fs::write(&S, "sibling").unwrap();

	let First_S =
		Scan::File::Parsed::<String>("watch-root-package-json", &S, |Text| {
			Text.to_string()
		})
		.expect("sibling");

	assert_eq!(&*First_S, "sibling");

	assert!(Scan::Metrics::Snapshot().Parsed_Writes >= 3);

	let (Dir_Digest, _) = Scan::Tree::Directory(&Dir).expect("directory");

	// Note_Write evicts the written file's parsed rows and the immediate
	// parent directory manifest row, so both re-run on the next read.
	assert!(Scan::Cache::Note_Write(&Root, &[B.clone()]) >= 1);

	let Before_B = Scan::Metrics::Snapshot();

	let Rewritten_B =
		Scan::File::Parsed::<String>("watch-root-package-json", &B, |_| {
			String::from("beta-rewritten")
		})
		.expect("rewritten b");

	assert_eq!(&*Rewritten_B, "beta-rewritten");

	assert!(Scan::Metrics::Snapshot().Parsed_Misses > Before_B.Parsed_Misses);

	let Before_Tree = Scan::Metrics::Snapshot();

	let (After_Note_Digest, _) =
		Scan::Tree::Directory(&Dir).expect("directory after note write");

	assert_eq!(After_Note_Digest, Dir_Digest);

	let After_Tree = Scan::Metrics::Snapshot();

	assert!(After_Tree.Directory_Misses > Before_Tree.Directory_Misses);

	assert!(
		After_Tree.Directory_Persisted_Misses
			> Before_Tree.Directory_Persisted_Misses
	);

	// Prefix invalidation drops every parsed kind and directory row below it,
	// but must not evict a sibling whose path only shares a string prefix.
	assert!(Scan::Cache::Invalidate_Prefix(&Dir) >= 3);

	let Kept_Sibling =
		Scan::File::Parsed::<String>("watch-root-package-json", &S, |_| {
			panic!(
				"component-boundary sibling must survive prefix invalidation"
			)
		})
		.expect("kept sibling");

	assert_eq!(&*Kept_Sibling, "sibling");

	assert_eq!(Scan::Cache::Invalidate_Prefix(&Root.join("MissingPrefix")), 0);

	let Before_Prefix = Scan::Metrics::Snapshot();

	let Prefix_A =
		Scan::File::Parsed::<String>("contribution-manifest-json", &A, |_| {
			String::from("alpha-prefix")
		})
		.expect("prefix a");

	assert_eq!(&*Prefix_A, "alpha-prefix");

	let Prefix_B =
		Scan::File::Parsed::<String>("watch-root-package-json", &B, |_| {
			String::from("beta-prefix")
		})
		.expect("prefix b");

	assert_eq!(&*Prefix_B, "beta-prefix");

	let Prefix_C = Scan::File::Parsed::<String>(
		"extension-browser-manifest-json",
		&C,
		|_| String::from("gamma-prefix"),
	)
	.expect("prefix c");

	assert_eq!(&*Prefix_C, "gamma-prefix");

	let After_Prefix = Scan::Metrics::Snapshot();

	assert!(After_Prefix.Parsed_Misses - Before_Prefix.Parsed_Misses >= 3);

	assert!(
		After_Prefix.Parsed_Persisted_Misses
			- Before_Prefix.Parsed_Persisted_Misses
			>= 3
	);

	let (Fresh_Digest, _) =
		Scan::Tree::Directory(&Dir).expect("fresh directory");

	assert_eq!(Fresh_Digest, Dir_Digest);

	// One parsed file changes and another is removed: collection evicts both
	// stale parsed rows and the stale directory manifest, keeps the untouched
	// parsed kind, and reports the GC counters.
	std::fs::write(&C, "gamma-changed").unwrap();

	std::fs::remove_file(&A).unwrap();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.File_Evicted >= 2);

	assert!(Report.Directory_Evicted >= 1);

	assert!(Report.Kept >= 1);

	assert!(Report.Errors == 0);

	let Gc = Scan::Metrics::Snapshot();

	assert!(Gc.Gc_Runs >= 1);

	assert!(Gc.Gc_Removed >= 3);

	assert!(Gc.Gc_Kept >= 1);

	assert!(Gc.Gc_Errors == 0);

	assert!(Gc.Line().contains("parsed_writes="));

	assert!(Gc.Line().contains("gc_removed="));

	let Before_Hit = Scan::Metrics::Snapshot();

	Scan::Cache::Clear();

	let Kept_B =
		Scan::File::Parsed::<String>("watch-root-package-json", &B, |_| {
			panic!("kept parsed kind must be reused from the persistent cache")
		})
		.expect("kept b");

	assert_eq!(&*Kept_B, "beta-prefix");

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Hits
			> Before_Hit.Parsed_Persisted_Hits
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
