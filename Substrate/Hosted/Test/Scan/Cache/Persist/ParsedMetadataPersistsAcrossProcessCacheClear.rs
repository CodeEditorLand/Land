//! # Hosted::Test::Scan::Cache::Persist::ParsedMetadataPersistsAcrossProcessCacheClear: parsed metadata persists across process cache clear
//!
//! ## Contract
//!
//! - With a bound root, `Scan::File::Parsed` MUST persist its value and reuse
//!   it after `Scan::Cache::Clear` with a persisted hit; a changed file MUST
//!   invalidate only its own parsed row and an unchanged file MUST keep its
//!   persisted row, with writes counted and a removed file refused rather than
//!   served.

/// Parsed metadata persists across a process-cache clear and invalidates only
/// changed files.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanPersist");

	Scan::Cache::Bind(&Root);

	let File = Root.join("persist.txt");

	let Other = Root.join("other.txt");

	std::fs::write(&File, "alpha").unwrap();

	std::fs::write(&Other, "gamma").unwrap();

	let Other_First = Scan::File::Parsed::<usize>(
		"scan-test-persist-other",
		&Other,
		|Text| Text.len(),
	)
	.expect("other parse");

	assert_eq!(*Other_First, 5);

	let First =
		Scan::File::Parsed::<usize>("scan-test-persist", &File, |Text| {
			Text.len()
		})
		.expect("first parse");

	assert_eq!(*First, 5);

	// Simulate a new process: drop every process-local record, keep the bound
	// persistent shared cache.
	Scan::Cache::Clear();

	let Before = Scan::Metrics::Snapshot();

	let Cached =
		Scan::File::Parsed::<usize>("scan-test-persist", &File, |_| {
			panic!("persistent parsed metadata must be reused")
		})
		.expect("persistent parse");

	assert_eq!(*Cached, 5);

	let After = Scan::Metrics::Snapshot();

	assert!(After.Parsed_Persisted_Hits > Before.Parsed_Persisted_Hits);

	assert!(After.Parsed_Persisted_Misses >= Before.Parsed_Persisted_Misses);

	// A changed file makes only its own parsed row stale and re-runs Parse.
	std::fs::write(&File, "beta!!").unwrap();

	let Changed =
		Scan::File::Parsed::<usize>("scan-test-persist", &File, |Text| {
			Text.len()
		})
		.expect("changed parse");

	assert_eq!(*Changed, 6);

	assert!(Scan::Metrics::Snapshot().Parsed_Persisted_Misses > 0);

	// Another unchanged file keeps its own persisted parsed row.
	let Other_Cached =
		Scan::File::Parsed::<usize>("scan-test-persist-other", &Other, |_| {
			panic!("unaffected parsed metadata must be reused")
		})
		.expect("other persistent parse");

	assert_eq!(*Other_Cached, 5);

	assert!(Scan::Metrics::Snapshot().Parsed_Writes >= 2);

	// A removed file is never served from the parsed cache.
	std::fs::remove_file(&File).unwrap();

	assert!(
		Scan::File::Parsed::<usize>("scan-test-persist", &File, |Text| {
			Text.len()
		})
		.is_err()
	);

	assert!(!Scan::Metrics::Line().is_empty());

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
