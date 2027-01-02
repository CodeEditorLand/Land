//! # Hosted::Test::Scan::Cache::Invalidate::InvalidatePrefixUnboundEvictsProcessRecords: unbound prefix invalidation evicts process records
//!
//! ## Contract
//!
//! - `Scan::Cache::Invalidate_Prefix` on an unbound cache MUST evict process
//!   parsed and directory records below the prefix (at least three records,
//!   directory and parsed counts zero) so the next parse recomputes.

/// Unbound prefix invalidation drops process parsed and directory records
/// below the prefix.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanPrefixUnbound");

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "alpha").unwrap();

	let First =
		Scan::File::Parsed::<String>("scan-test-prefix-unbound", &A, |Text| {
			Text.to_string()
		})
		.expect("first");

	assert_eq!(&*First, "alpha");

	let _ = Scan::Tree::Directory(&Dir).expect("directory");

	assert!(Scan::Cache::Bound_Root().is_none());

	let (Files, Directories, Parsed) = Scan::Cache::Counts();

	assert!(Files >= 1);

	assert!(Directories >= 1);

	assert!(Parsed >= 1);

	assert!(Scan::Cache::Invalidate_Prefix(&Dir) >= 3);

	let (_, Directories_After, Parsed_After) = Scan::Cache::Counts();

	assert_eq!(Directories_After, 0);

	assert_eq!(Parsed_After, 0);

	let Second =
		Scan::File::Parsed::<String>("scan-test-prefix-unbound", &A, |_| {
			String::from("after-prefix")
		})
		.expect("second");

	assert_eq!(&*Second, "after-prefix");

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
