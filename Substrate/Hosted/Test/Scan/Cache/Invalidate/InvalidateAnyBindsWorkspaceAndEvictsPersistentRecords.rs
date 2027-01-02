//! # Hosted::Test::Scan::Cache::Invalidate::InvalidateAnyBindsWorkspaceAndEvictsPersistentRecords: invalidate-any binds the workspace and evicts persistent records
//!
//! ## Contract
//!
//! - `Scan::Cache::Invalidate_Any` on an unbound path under a workspace root
//!   MUST bind that workspace root and evict the file's persistent parsed
//!   record so the next parse recomputes.

/// `Scan::Cache::Invalidate_Any` binds the owning workspace and evicts the
/// persistent parsed row.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanInvalidateAny");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("source.rs");

	std::fs::write(&File, "alpha").unwrap();

	let First = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any",
		&File,
		|Text| Text.to_string(),
	)
	.expect("first");

	assert_eq!(&*First, "alpha");

	Scan::Cache::Unbind();

	assert!(Scan::Cache::Invalidate_Any(&File) >= 1);

	let Second =
		Scan::File::Parsed::<String>("scan-test-invalidate-any", &File, |_| {
			String::from("after-invalidate")
		})
		.expect("second");

	assert_eq!(&*Second, "after-invalidate");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
