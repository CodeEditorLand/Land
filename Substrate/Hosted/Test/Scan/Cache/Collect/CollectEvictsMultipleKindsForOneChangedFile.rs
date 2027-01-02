//! # Hosted::Test::Scan::Cache::Collect::CollectEvictsMultipleKindsForOneChangedFile: collection evicts all parsed kinds of one changed file
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect_After_Write` MUST evict every parsed row for one
//!   changed file across multiple kinds (`File_Evicted = 2`, `Kept = 0`,
//!   `Gc_Removed` delta), and subsequent parses MUST recompute and persist for
//!   reuse after `Scan::Cache::Clear`.

/// A changed file evicts all its parsed kinds, and the rewritten rows persist
/// for reuse.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanMultiKindStale");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("shared.json");

	std::fs::write(&File, "v1").unwrap();

	let First_A =
		Scan::File::Parsed::<String>("scan-test-multi-kind-a", &File, |Text| {
			Text.to_string()
		})
		.expect("first a");

	assert_eq!(&*First_A, "v1");

	let First_B =
		Scan::File::Parsed::<String>("scan-test-multi-kind-b", &File, |Text| {
			Text.to_string()
		})
		.expect("first b");

	assert_eq!(&*First_B, "v1");

	std::fs::write(&File, "v2").unwrap();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert_eq!(Report.File_Evicted, 2);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= Before.Gc_Removed + 2);

	let New_A =
		Scan::File::Parsed::<String>("scan-test-multi-kind-a", &File, |_| {
			String::from("a-v2")
		})
		.expect("new a");

	assert_eq!(&*New_A, "a-v2");

	let New_B =
		Scan::File::Parsed::<String>("scan-test-multi-kind-b", &File, |_| {
			String::from("b-v2")
		})
		.expect("new b");

	assert_eq!(&*New_B, "b-v2");

	Scan::Cache::Clear();

	let Hit_A =
		Scan::File::Parsed::<String>("scan-test-multi-kind-a", &File, |_| {
			panic!("recomputed a must be reused from persistent cache")
		})
		.expect("hit a");

	assert_eq!(&*Hit_A, "a-v2");

	let Hit_B =
		Scan::File::Parsed::<String>("scan-test-multi-kind-b", &File, |_| {
			panic!("recomputed b must be reused from persistent cache")
		})
		.expect("hit b");

	assert_eq!(&*Hit_B, "b-v2");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
