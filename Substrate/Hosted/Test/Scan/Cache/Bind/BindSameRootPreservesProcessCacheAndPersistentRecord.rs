//! # Hosted::Test::Scan::Cache::Bind::BindSameRootPreservesProcessCacheAndPersistentRecord: binding the same root preserves caches
//!
//! ## Contract
//!
//! - Re-binding the same workspace root MUST keep `Bound_Root`, `Persistent`,
//!   `Ensure_Bound`, the process cache and the persisted parsed record intact,
//!   without re-parsing or eviction.

/// Re-binding the same root preserves process and persistent parsed records.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanBindIdempotent");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	Scan::Cache::Bind(&Root);

	let First = Scan::File::Parsed::<String>(
		"scan-test-bind-idempotent",
		&File,
		|Text| Text.to_string(),
	)
	.expect("first");

	assert_eq!(&*First, "alpha");

	let Expected_Root = Scan::Cache::Bound_Root().expect("root");

	assert!(Scan::Cache::Persistent().is_some());

	Scan::Cache::Bind(&Root);

	assert_eq!(Scan::Cache::Bound_Root(), Some(Expected_Root.clone()));

	assert!(Scan::Cache::Ensure_Bound(&File));

	assert_eq!(Scan::Cache::Bound_Root(), Some(Expected_Root));

	let Before_Process = Scan::Metrics::Snapshot();

	let Process_Hit = Scan::File::Parsed::<String>(
		"scan-test-bind-idempotent",
		&File,
		|_| panic!("process cache must survive re-binding the same root"),
	)
	.expect("process hit");

	assert_eq!(&*Process_Hit, "alpha");

	assert!(Scan::Metrics::Snapshot().Parsed_Hits > Before_Process.Parsed_Hits);

	Scan::Cache::Clear();

	let Before_Persistent = Scan::Metrics::Snapshot();

	let Persistent_Hit = Scan::File::Parsed::<String>(
		"scan-test-bind-idempotent",
		&File,
		|_| panic!("persistent record must survive re-binding the same root"),
	)
	.expect("persistent hit");

	assert_eq!(&*Persistent_Hit, "alpha");

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Hits
			> Before_Persistent.Parsed_Persisted_Hits
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
