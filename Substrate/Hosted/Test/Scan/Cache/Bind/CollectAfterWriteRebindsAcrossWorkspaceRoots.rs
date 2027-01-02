//! # Hosted::Test::Scan::Cache::Bind::CollectAfterWriteRebindsAcrossWorkspaceRoots: collect after write rebinds across workspace roots
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect_After_Write(RootA)` while bound to RootB MUST rebind
//!   to RootA, keep RootA's parsed row, leave RootB's persistent row under its
//!   own cache root, and report no evictions or errors.

/// `Scan::Cache::Collect_After_Write` rebinds to the requested root while
/// preserving both roots' persisted rows.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let RootA = crate::Support::Root::Fn("HostedScanCollectRootA");

	let RootB = crate::Support::Root::Fn("HostedScanCollectRootB");

	std::fs::write(RootA.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	std::fs::write(RootB.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let A = RootA.join("a.json");

	let B = RootB.join("b.json");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	Scan::Cache::Bind(&RootA);

	let First_A =
		Scan::File::Parsed::<String>("scan-test-collect-root", &A, |Text| {
			Text.to_string()
		})
		.expect("a");

	assert_eq!(&*First_A, "alpha");

	let Expected_A = Scan::Cache::Bound_Root().expect("root a");

	Scan::Cache::Bind(&RootB);

	let First_B =
		Scan::File::Parsed::<String>("scan-test-collect-root", &B, |Text| {
			Text.to_string()
		})
		.expect("b");

	assert_eq!(&*First_B, "beta");

	let Report = Scan::Cache::Collect_After_Write(&RootA);

	assert!(Report.Bound);

	assert_eq!(Scan::Cache::Bound_Root(), Some(Expected_A));

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Errors, 0);

	Scan::Cache::Clear();

	let Hit_A =
		Scan::File::Parsed::<String>("scan-test-collect-root", &A, |_| {
			panic!("root A persistent row must be reused")
		})
		.expect("hit a");

	assert_eq!(&*Hit_A, "alpha");

	Scan::Cache::Bind(&RootB);

	Scan::Cache::Clear();

	let Hit_B =
		Scan::File::Parsed::<String>("scan-test-collect-root", &B, |_| {
			panic!("root B persistent row must be reused")
		})
		.expect("hit b");

	assert_eq!(&*Hit_B, "beta");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&RootA);

	let _ = std::fs::remove_dir_all(&RootB);
}

use Hosted::Scan;
