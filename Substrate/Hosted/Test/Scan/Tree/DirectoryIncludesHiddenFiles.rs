//! # Hosted::Test::Scan::Tree::DirectoryIncludesHiddenFiles: directory includes
//! dot-prefixed files
//!
//! ## Contract
//!
//! - `Scan::Tree::{Directory, Manifest}` MUST include dot-prefixed regular
//!   files in sorted manifest rows and count their bytes in the reported size.

/// `Scan::Tree::Directory` includes hidden files in the canonical manifest.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanHidden");

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	std::fs::write(Dir.join(".hidden"), "h").unwrap();

	std::fs::write(Dir.join("A.txt"), "a").unwrap();

	let (SHA, Bytes) = Scan::Tree::Directory(&Dir).expect("directory");

	let mut Material = Vec::new();

	Material.extend_from_slice(b".hidden\0");

	Material.extend_from_slice(Digest::Bytes::Fn(b"h").as_bytes());

	Material.push(b'\n');

	Material.extend_from_slice(b"A.txt\0");

	Material.extend_from_slice(Digest::Bytes::Fn(b"a").as_bytes());

	Material.push(b'\n');

	assert_eq!(SHA, Digest::Bytes::Fn(&Material));

	assert_eq!(Bytes, 2);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("manifest"), Material);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
