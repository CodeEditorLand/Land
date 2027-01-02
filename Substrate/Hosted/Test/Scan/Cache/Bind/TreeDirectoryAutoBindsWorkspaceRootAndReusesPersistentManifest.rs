//! # Hosted::Test::Scan::Cache::Bind::TreeDirectoryAutoBindsWorkspaceRootAndReusesPersistentManifest: tree directory auto-binds and reuses persisted manifest
//!
//! ## Contract
//!
//! - `Scan::Tree::Directory` without an explicit `Scan::Cache::Bind` MUST
//!   resolve and bind the workspace root, and after `Scan::Cache::Clear` MUST
//!   reuse the persisted directory manifest with a persisted hit and the same
//!   digest, bytes and manifest.

/// `Scan::Tree::Directory` auto-binds the workspace root and reuses the
/// persisted manifest after a clear.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanTreeAutoBind");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	std::fs::write(Dir.join("A.txt"), "alpha").unwrap();

	let (SHA, Bytes) = Scan::Tree::Directory(&Dir).expect("first directory");

	assert!(Scan::Cache::Bound_Root().is_some());

	let Manifest = Scan::Tree::Manifest(&Dir).expect("manifest");

	Scan::Cache::Clear();

	let Before = Scan::Metrics::Snapshot();

	let (Cached, Cached_Bytes) =
		Scan::Tree::Directory(&Dir).expect("persisted directory");

	assert_eq!((Cached, Cached_Bytes), (SHA, Bytes));

	assert!(
		Scan::Metrics::Snapshot().Directory_Persisted_Hits
			> Before.Directory_Persisted_Hits
	);

	assert_eq!(
		Scan::Tree::Manifest(&Dir).expect("persisted manifest"),
		Manifest
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
