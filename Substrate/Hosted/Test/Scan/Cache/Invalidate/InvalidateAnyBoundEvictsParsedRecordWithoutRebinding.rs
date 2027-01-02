//! # Hosted::Test::Scan::Cache::Invalidate::InvalidateAnyBoundEvictsParsedRecordWithoutRebinding: bound invalidate-any evicts without rebinding
//!
//! ## Contract
//!
//! - `Scan::Cache::Invalidate_Any` on an already bound cache MUST evict the
//!   parsed record without changing `Bound_Root`, and `Invalidate_Path` for a
//!   missing path MUST return `0`.

/// Bound invalidate-any evicts the parsed record, keeps the bound root, and a
/// missing path invalidates nothing.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanInvalidateAnyBound");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	Scan::Cache::Bind(&Root);

	let Root_Path = Scan::Cache::Bound_Root().expect("root");

	let First = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any-bound",
		&File,
		|Text| Text.to_string(),
	)
	.expect("first");

	assert_eq!(&*First, "alpha");

	assert!(Scan::Cache::Invalidate_Any(&File) >= 1);

	assert_eq!(Scan::Cache::Bound_Root(), Some(Root_Path));

	let Second = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any-bound",
		&File,
		|_| String::from("after-invalidate"),
	)
	.expect("second");

	assert_eq!(&*Second, "after-invalidate");

	assert_eq!(Scan::Cache::Invalidate_Path(&Root.join("missing.txt")), 0);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
