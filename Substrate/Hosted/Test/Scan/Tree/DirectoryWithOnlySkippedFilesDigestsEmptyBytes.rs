//! # Hosted::Test::Scan::Tree::DirectoryWithOnlySkippedFilesDigestsEmptyBytes:
//! directory with only skipped files digests empty bytes
//!
//! ## Contract
//!
//! - A directory containing only pruned build/cache files (`Target`,
//!   `node_modules`) MUST digest empty bytes with an empty manifest and an
//!   empty `Scan::Tree::Glob` result.
//! - `Scan::Size::Bytes` MUST NOT prune build/cache directories and MUST still
//!   sum those files.

/// A directory with only skipped files reports the empty digest while size
/// still sums every file.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanOnlySkipped");

	std::fs::create_dir_all(Root.join("Target")).unwrap();

	std::fs::create_dir_all(Root.join("node_modules")).unwrap();

	std::fs::write(Root.join("Target").join("T.txt"), "one").unwrap();

	std::fs::write(Root.join("node_modules").join("N.txt"), "two").unwrap();

	let (SHA, Bytes) = Scan::Tree::Directory(&Root).expect("directory");

	assert_eq!(SHA, Digest::Bytes::Fn(b""));

	assert_eq!(Bytes, 0);

	assert_eq!(
		Scan::Tree::Manifest(&Root).expect("manifest"),
		Vec::<u8>::new()
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "**/*").expect("glob"),
		(String::new(), 0)
	);

	// Size does not prune build/cache directories, so it still sums both files.
	assert_eq!(Scan::Size::Bytes(&Root).expect("size"), 6);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
