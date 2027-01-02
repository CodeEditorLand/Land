//! # Hosted::Test::Scan::File::StampOwnerMatchesIncrementalView: one metadata
//! stamp owner behind the retained Incremental alias
//!
//! ## Contract
//!
//! - `Hosted::Scan::Stamp::Read` MUST be the one stamp reader: it returns the
//!   same value and type as `Hosted::Derivation::Incremental::Stamp::Read` for
//!   one file, reports `Is_File`/`Size`/`Trusted` for a regular file, marks a
//!   directory untrusted, and returns the underlying I/O error for a missing
//!   path.
//! - `Hosted::Scan::Cache::Source_Of` MUST label the stamp from the shared
//!   `FactScan::Digest::JSON` encoding and change when the file changes.
//!
//! ## Limits
//!
//! - Temporary tree only; host metadata values are not pinned beyond the
//!   stability across the two owner names.

/// The scan stamp owner reads metadata and matches the Incremental alias.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanStampOwner");

	let File = Root.join("stamp.txt");

	std::fs::write(&File, "stamp").expect("write");

	let Stamp = Hosted::Scan::Stamp::Read(&File).expect("scan stamp");

	let View = Hosted::Derivation::Incremental::Stamp::Read(&File)
		.expect("view stamp");

	assert_eq!(Stamp, View);

	let Same_Type: Hosted::Derivation::Incremental::Stamp = Stamp;

	assert_eq!(Same_Type, Stamp);

	assert!(Stamp.Is_File);

	assert_eq!(Stamp.Size, 5);

	assert_eq!(Stamp.Trusted, cfg!(any(unix, windows)));

	let Source = Hosted::Scan::Cache::Source_Of(&Stamp);

	assert_eq!(
		Source,
		Hosted::FactScan::Digest::JSON::Fn(&Stamp).expect("json source")
	);

	assert_eq!(Hosted::Scan::Cache::Source_Of(&View), Source);

	std::fs::write(&File, "stamp-plus").expect("rewrite");

	let Changed = Hosted::Scan::Stamp::Read(&File).expect("changed stamp");

	assert_eq!(Changed, Hosted::Derivation::Incremental::Stamp::Read(&File).expect("view changed"));

	assert_ne!(Hosted::Scan::Cache::Source_Of(&Changed), Source);

	// A directory is not a regular file and never trusted.
	let Directory = Hosted::Scan::Stamp::Read(&Root).expect("directory stamp");

	assert!(!Directory.Is_File);

	assert!(!Directory.Trusted);

	// A missing path returns the underlying I/O error.
	let Missing = Root.join("missing.txt");

	assert_eq!(
		Hosted::Scan::Stamp::Read(&Missing)
			.expect_err("missing stamp")
			.kind(),
		std::io::ErrorKind::NotFound
	);

	let _ = std::fs::remove_dir_all(&Root);
}
