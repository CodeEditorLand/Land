//! # Hosted::Test::Scan::Cache::Bind::UnbindKeepsProcessCacheAndStopsPersistentReuse: unbind keeps process cache and stops persistent reuse
//!
//! ## Contract
//!
//! - `Scan::Cache::Unbind` MUST clear `Bound_Root` and `Persistent`, MUST stop
//!   `Ensure_Bound` and persistent reuse, and MUST keep process cache rows
//!   serving hits until `Scan::Cache::Clear`.
//! - Re-binding the same root after unbind MUST reuse the persistent record
//!   written before unbind.

/// `Scan::Cache::Unbind` keeps process hits, stops persistent reuse, and
/// re-binding recovers the persisted record.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanUnbind");

	Scan::Cache::Bind(&Root);

	let File = Root.join("source.txt");

	std::fs::write(&File, "alpha").unwrap();

	let First =
		Scan::File::Parsed::<String>("scan-test-unbind", &File, |Text| {
			Text.to_string()
		})
		.expect("first");

	assert_eq!(&*First, "alpha");

	Scan::Cache::Unbind();

	assert!(Scan::Cache::Bound_Root().is_none());

	assert!(Scan::Cache::Persistent().is_none());

	assert!(!Scan::Cache::Ensure_Bound(&File));

	let Before_Hit = Scan::Metrics::Snapshot();

	let Process_Hit =
		Scan::File::Parsed::<String>("scan-test-unbind", &File, |_| {
			panic!("process cache must survive Unbind")
		})
		.expect("process hit");

	assert_eq!(&*Process_Hit, "alpha");

	assert!(Scan::Metrics::Snapshot().Parsed_Hits > Before_Hit.Parsed_Hits);

	Scan::Cache::Clear();

	assert_eq!(Scan::Cache::Counts(), (0, 0, 0));

	let Before_Unbound = Scan::Metrics::Snapshot();

	let Recomputed =
		Scan::File::Parsed::<String>("scan-test-unbind", &File, |_| {
			String::from("unbound-recomputed")
		})
		.expect("unbound parse");

	assert_eq!(&*Recomputed, "unbound-recomputed");

	let After_Unbound = Scan::Metrics::Snapshot();

	assert!(Scan::Cache::Bound_Root().is_none());

	assert_eq!(
		After_Unbound.Parsed_Persisted_Hits,
		Before_Unbound.Parsed_Persisted_Hits
	);

	assert_eq!(
		After_Unbound.Parsed_Persisted_Misses,
		Before_Unbound.Parsed_Persisted_Misses
	);

	// Re-binding the root reuses the persistent record written before Unbind.
	Scan::Cache::Bind(&Root);

	Scan::Cache::Clear();

	let Before_Rebind = Scan::Metrics::Snapshot();

	let Persisted =
		Scan::File::Parsed::<String>("scan-test-unbind", &File, |_| {
			panic!("re-bound root must reuse its persistent record")
		})
		.expect("rebound persistent");

	assert_eq!(&*Persisted, "alpha");

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Hits
			> Before_Rebind.Parsed_Persisted_Hits
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
