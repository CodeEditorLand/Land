//! # Hosted::Test::Scan::Cache::Invalidate::NoteWriteRebindsAcrossWorkspaceRootsAndEvictsPersistentRows: note-write rebinds workspace roots and evicts persistent rows
//!
//! ## Contract
//!
//! - `Scan::Cache::Note_Write(RootA, [])` MUST rebind to RootA and evict
//!   nothing; `Note_Write(RootA, [A])` after binding RootB MUST rebind to
//!   RootA, evict RootA's row so the rewrite persists, and leave RootB's
//!   persistent row intact under its own cache root.

/// `Scan::Cache::Note_Write` rebinds to the written root and evicts only that
/// root's row.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let RootA = crate::Support::Root::Fn("HostedScanMultiRootA");

	let RootB = crate::Support::Root::Fn("HostedScanMultiRootB");

	std::fs::write(RootA.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	std::fs::write(RootB.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let A = RootA.join("a.json");

	let B = RootB.join("b.json");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	Scan::Cache::Bind(&RootA);

	let Parsed_A =
		Scan::File::Parsed::<String>("scan-test-multi-root", &A, |Text| {
			Text.to_string()
		})
		.expect("a");

	assert_eq!(&*Parsed_A, "alpha");

	Scan::Cache::Bind(&RootB);

	let Parsed_B =
		Scan::File::Parsed::<String>("scan-test-multi-root", &B, |Text| {
			Text.to_string()
		})
		.expect("b");

	assert_eq!(&*Parsed_B, "beta");

	// Empty Note_Write still rebinds the requested root and evicts nothing.
	Scan::Cache::Bind(&RootA);

	let Expected_Root = Scan::Cache::Bound_Root().expect("root a");

	Scan::Cache::Bind(&RootB);

	assert_eq!(Scan::Cache::Note_Write(&RootA, &[]), 0);

	assert_eq!(Scan::Cache::Bound_Root(), Some(Expected_Root));

	Scan::Cache::Bind(&RootB);

	// Note_Write for RootA rebinds from RootB and evicts RootA's persistent
	// row.
	assert!(Scan::Cache::Note_Write(&RootA, &[A.clone()]) >= 1);

	let Rewritten_A =
		Scan::File::Parsed::<String>("scan-test-multi-root", &A, |_| {
			String::from("alpha-rewritten")
		})
		.expect("rewritten a");

	assert_eq!(&*Rewritten_A, "alpha-rewritten");

	Scan::Cache::Clear();

	let Persistent_A =
		Scan::File::Parsed::<String>("scan-test-multi-root", &A, |_| {
			panic!("fresh RootA persistent row must be reused")
		})
		.expect("persistent a");

	assert_eq!(&*Persistent_A, "alpha-rewritten");

	// RootB's persistent row remains intact under its own cache root.
	Scan::Cache::Bind(&RootB);

	Scan::Cache::Clear();

	let Persistent_B =
		Scan::File::Parsed::<String>("scan-test-multi-root", &B, |_| {
			panic!("RootB persistent row must be reused")
		})
		.expect("persistent b");

	assert_eq!(&*Persistent_B, "beta");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&RootA);

	let _ = std::fs::remove_dir_all(&RootB);
}

use Hosted::Scan;
