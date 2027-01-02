//! # Hosted::Test::Scan::Tree::FingerprintOfTracksTreeChanges: tree fingerprint
//! tracks content changes
//!
//! ## Contract
//!
//! - `Scan::Tree::Fingerprint_Of` MUST return the same fingerprint for an
//!   unchanged tree and a different fingerprint after a file changes, and MUST
//!   refuse a file path or a missing path through `Result`.

/// `Scan::Tree::Fingerprint_Of` is stable for an unchanged tree and changes
/// with its files.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanFingerprint");

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "one").unwrap();

	let First = Scan::Tree::Fingerprint_Of(&Dir).expect("first fingerprint");

	assert!(First.is_some());

	let Again = Scan::Tree::Fingerprint_Of(&Dir).expect("again fingerprint");

	assert_eq!(Again, First);

	std::fs::write(&A, "two").unwrap();

	let Changed =
		Scan::Tree::Fingerprint_Of(&Dir).expect("changed fingerprint");

	assert!(Changed.is_some());

	assert_ne!(Changed, First);

	let File = Root.join("file.txt");

	std::fs::write(&File, "x").unwrap();

	assert!(Scan::Tree::Fingerprint_Of(&File).is_err());

	assert!(Scan::Tree::Fingerprint_Of(&Root.join("Missing")).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
