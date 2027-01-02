//! # Hosted::Test::Scan::Cache::Invalidate::NoteWriteInvalidatesMultiplePathsAndParents: note-write invalidates multiple paths and parent manifests
//!
//! ## Contract
//!
//! - `Scan::Cache::Note_Write` with multiple written paths MUST evict every
//!   named parsed row and immediate parent directory manifest (at least four
//!   removed) while preserving sibling parsed rows; reparses and directory
//!   recomputations MUST count misses and persist for reuse after
//!   `Scan::Cache::Clear`.

/// `Scan::Cache::Note_Write` drops several written rows and their parent
/// manifests but keeps siblings.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanNoteWriteMulti");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let D1 = Root.join("D1");

	let D2 = Root.join("D2");

	std::fs::create_dir_all(&D1).unwrap();

	std::fs::create_dir_all(&D2).unwrap();

	let A = D1.join("A.json");

	let B = D2.join("B.json");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	let S = D1.join("S.json");

	std::fs::write(&S, "sibling").unwrap();

	let First_S =
		Scan::File::Parsed::<String>("scan-test-note-multi", &S, |Text| {
			Text.to_string()
		})
		.expect("first sibling");

	assert_eq!(&*First_S, "sibling");

	let First_A =
		Scan::File::Parsed::<String>("scan-test-note-multi", &A, |Text| {
			Text.to_string()
		})
		.expect("first a");

	assert_eq!(&*First_A, "alpha");

	let First_B =
		Scan::File::Parsed::<String>("scan-test-note-multi", &B, |Text| {
			Text.to_string()
		})
		.expect("first b");

	assert_eq!(&*First_B, "beta");

	let (Digest_D1, _) = Scan::Tree::Directory(&D1).expect("directory d1");

	let (Digest_D2, _) = Scan::Tree::Directory(&D2).expect("directory d2");

	let Removed = Scan::Cache::Note_Write(&Root, &[A.clone(), B.clone()]);

	assert!(Removed >= 4);

	let Kept_S =
		Scan::File::Parsed::<String>("scan-test-note-multi", &S, |_| {
			panic!(
				"sibling parsed row must survive parent directory invalidation"
			)
		})
		.expect("kept sibling");

	assert_eq!(&*Kept_S, "sibling");

	let Before_Reparse = Scan::Metrics::Snapshot();

	let New_A =
		Scan::File::Parsed::<String>("scan-test-note-multi", &A, |_| {
			String::from("alpha-rewritten")
		})
		.expect("new a");

	assert_eq!(&*New_A, "alpha-rewritten");

	let New_B =
		Scan::File::Parsed::<String>("scan-test-note-multi", &B, |_| {
			String::from("beta-rewritten")
		})
		.expect("new b");

	assert_eq!(&*New_B, "beta-rewritten");

	let After_Reparse = Scan::Metrics::Snapshot();

	assert!(After_Reparse.Parsed_Misses >= Before_Reparse.Parsed_Misses + 2);

	assert!(
		After_Reparse.Parsed_Persisted_Misses
			>= Before_Reparse.Parsed_Persisted_Misses + 2
	);

	let Before_Tree = Scan::Metrics::Snapshot();

	let (After_D1, _) = Scan::Tree::Directory(&D1).expect("recomputed d1");

	let (After_D2, _) = Scan::Tree::Directory(&D2).expect("recomputed d2");

	assert_eq!(After_D1, Digest_D1);

	assert_eq!(After_D2, Digest_D2);

	let After_Tree = Scan::Metrics::Snapshot();

	assert!(After_Tree.Directory_Misses >= Before_Tree.Directory_Misses + 2);

	assert!(
		After_Tree.Directory_Persisted_Misses
			>= Before_Tree.Directory_Persisted_Misses + 2
	);

	Scan::Cache::Clear();

	let Hit_A =
		Scan::File::Parsed::<String>("scan-test-note-multi", &A, |_| {
			panic!("rewritten parsed a must be reused")
		})
		.expect("hit a");

	assert_eq!(&*Hit_A, "alpha-rewritten");

	let Hit_B =
		Scan::File::Parsed::<String>("scan-test-note-multi", &B, |_| {
			panic!("rewritten parsed b must be reused")
		})
		.expect("hit b");

	assert_eq!(&*Hit_B, "beta-rewritten");

	let Hit_S =
		Scan::File::Parsed::<String>("scan-test-note-multi", &S, |_| {
			panic!(
				"sibling persistent parsed row must survive parent invalidation"
			)
		})
		.expect("hit sibling");

	assert_eq!(&*Hit_S, "sibling");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
