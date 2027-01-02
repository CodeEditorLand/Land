//! # Hosted::Test::Scan::Cache::Bind::ParsedAutoBindsWorkspaceRootAndReusesPersistentRecord: parsed metadata auto-binds the workspace root
//!
//! ## Contract
//!
//! - `Scan::File::Parsed` without an explicit `Scan::Cache::Bind` MUST resolve
//!   the workspace root from the file path, bind the persistent cache, and
//!   reuse the persisted parsed record after `Scan::Cache::Clear`.

/// `Scan::File::Parsed` auto-binds the workspace root and reuses the
/// persisted parsed record.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanAutoBind");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let File = Root.join("source.rs");

	std::fs::write(&File, "alpha").unwrap();

	// No explicit Bind: Parsed resolves the workspace root and binds itself.
	let First =
		Scan::File::Parsed::<String>("scan-test-autobind", &File, |Text| {
			Text.to_string()
		})
		.expect("first");

	assert_eq!(&*First, "alpha");

	assert!(Scan::Cache::Bound_Root().is_some());

	Scan::Cache::Clear();

	let Cached =
		Scan::File::Parsed::<String>("scan-test-autobind", &File, |_| {
			panic!("auto-bound persistent parsed metadata must be reused")
		})
		.expect("cached");

	assert_eq!(&*Cached, "alpha");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
