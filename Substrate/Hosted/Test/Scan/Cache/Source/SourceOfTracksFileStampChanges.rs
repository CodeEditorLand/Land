//! Hosted::Test::Scan::Cache::Source::SourceOfTracksFileStampChanges: cache source label tracks file stamp changes
//!
//! ## Contract
//!
//! - `Scan::Cache::Source_Of` MUST return the same source label for an
//!   unchanged file stamp and a different label after the file content
//!   changes.

/// `Scan::Cache::Source_Of` labels a file stamp and changes when the file
/// changes.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanSourceOf");

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let First = Hosted::Derivation::Incremental::Stamp::Read(&File)
		.expect("first stamp");

	let First_Source = Scan::Cache::Source_Of(&First);

	let Again = Hosted::Derivation::Incremental::Stamp::Read(&File)
		.expect("again stamp");

	assert_eq!(Scan::Cache::Source_Of(&Again), First_Source);

	std::fs::write(&File, "alpha-plus").unwrap();

	let Changed = Hosted::Derivation::Incremental::Stamp::Read(&File)
		.expect("changed stamp");

	assert_ne!(Scan::Cache::Source_Of(&Changed), First_Source);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
