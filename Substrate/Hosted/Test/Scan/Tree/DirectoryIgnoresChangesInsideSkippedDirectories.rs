//! # Hosted::Test::Scan::Tree::DirectoryIgnoresChangesInsideSkippedDirectories:
//! changes inside skipped directories are ignored
//!
//! ## Contract
//!
//! - `Scan::Tree::Directory` MUST reuse the process directory record and MUST
//!   ignore changes inside pruned build/cache directories, keeping the digest
//!   and manifest unchanged with directory hits.

/// Changes inside a skipped directory do not invalidate the cached directory
/// digest.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanSkippedChanges");

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(Dir.join("Target")).unwrap();

	std::fs::write(Dir.join("A.txt"), "a").unwrap();

	std::fs::write(Dir.join("Target").join("T.txt"), "one").unwrap();

	let (First, _) = Scan::Tree::Directory(&Dir).expect("first");

	let Manifest = Scan::Tree::Manifest(&Dir).expect("manifest");

	let Before = Scan::Metrics::Snapshot();

	let (Second, _) = Scan::Tree::Directory(&Dir).expect("second");

	assert_eq!(Second, First);

	assert!(Scan::Metrics::Snapshot().Directory_Hits > Before.Directory_Hits);

	std::fs::write(Dir.join("Target").join("T.txt"), "two").unwrap();

	let Before_After = Scan::Metrics::Snapshot();

	let (Third, _) = Scan::Tree::Directory(&Dir).expect("third");

	assert_eq!(Third, First);

	assert!(
		Scan::Metrics::Snapshot().Directory_Hits > Before_After.Directory_Hits
	);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("manifest"), Manifest);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
