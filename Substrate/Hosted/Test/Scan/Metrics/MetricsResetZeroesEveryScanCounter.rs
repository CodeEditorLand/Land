//! # Hosted::Test::Scan::Metrics::MetricsResetZeroesEveryScanCounter: metrics
//! reset zeroes every scan counter
//!
//! ## Contract
//!
//! - `Scan::Metrics::Reset` MUST zero every scan counter so
//!   `Scan::Metrics::Snapshot` equals `Default::default()`, and `Line` MUST
//!   start with `scan_cache ` and report zero counters.
//! - `Scan::Metrics::Line` MUST equal the line rendered by
//!   `Scan::Metrics::Snapshot`.

/// `Scan::Metrics::Reset` zeroes every counter and the rendered line matches
/// the reset snapshot.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanMetricsReset");

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let _ = Scan::File::Text(&File).expect("text");

	let _ = Scan::File::Digest(&File).expect("digest");

	let _ = Scan::File::Parsed::<String>(
		"scan-test-metrics-reset",
		&File,
		|Text| Text.to_string(),
	)
	.expect("parsed");

	let Before = Scan::Metrics::Snapshot();

	assert!(Before.File_Hits > 0 || Before.File_Misses > 0);

	assert!(Before.Text_Misses > 0);

	assert!(Before.Parsed_Misses > 0);

	Scan::Metrics::Reset();

	let Reset = Scan::Metrics::Snapshot();

	assert_eq!(Reset, Default::default());

	let Line = Reset.Line();

	assert!(Line.starts_with("scan_cache "));

	assert!(Line.contains("file_hits=0"));

	assert!(Line.contains("gc_runs=0"));

	assert_eq!(Scan::Metrics::Line(), Line);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
