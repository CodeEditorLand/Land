//! # Hosted::Test::Scan::Cache::Invalidate::InvalidateAnyWithoutWorkspaceEvictsProcessRecord: invalidate-any without a workspace evicts process records
//!
//! ## Contract
//!
//! - `Scan::Cache::Invalidate_Any` on a path without a workspace root MUST
//!   evict the process parsed record and leave `Bound_Root` unset so the next
//!   parse recomputes.

/// `Scan::Cache::Invalidate_Any` evicts the process record without binding
/// when no workspace exists.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanInvalidateAnyUnbound");

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let First = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any-unbound",
		&File,
		|Text| Text.to_string(),
	)
	.expect("first");

	assert_eq!(&*First, "alpha");

	assert!(Scan::Cache::Bound_Root().is_none());

	assert!(Scan::Cache::Invalidate_Any(&File) >= 1);

	assert!(Scan::Cache::Bound_Root().is_none());

	let Second = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any-unbound",
		&File,
		|_| String::from("after-invalidate"),
	)
	.expect("second");

	assert_eq!(&*Second, "after-invalidate");

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
