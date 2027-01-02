//! # Hosted::Test::Scan::Tree::LargeTreeManifestMatchesCanonicalRowsAndStreamsBoundedFiles: large tree manifest through bounded file streaming
//!
//! ## Contract
//!
//! - `Scan::Tree::{Directory, Manifest}` MUST match the canonical sorted
//!   manifest rows and `Hosted::Digest::Tree::Directory` for large multi-chunk
//!   files, MUST report the summed byte length, and MUST preserve the manifest
//!   bytes.

/// A large tree produces the canonical manifest and agrees with the tree
/// digest facade.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedScanTreeLarge");

	let Dir = Root.join("tree");

	std::fs::create_dir_all(Dir.join("Sub")).unwrap();

	let First: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 7) % 251) as u8).collect();

	let Second: Vec<u8> =
		(0..150_000usize).map(|Index| ((Index * 13) % 253) as u8).collect();

	std::fs::write(Dir.join("A.bin"), &First).unwrap();

	std::fs::write(Dir.join("Sub/B.bin"), &Second).unwrap();

	let mut Material = Vec::new();

	Material.extend_from_slice(b"A.bin\0");

	Material.extend_from_slice(Digest::Bytes::Fn(&First).as_bytes());

	Material.push(b'\n');

	Material.extend_from_slice(b"Sub/B.bin\0");

	Material.extend_from_slice(Digest::Bytes::Fn(&Second).as_bytes());

	Material.push(b'\n');

	let Expected = Digest::Bytes::Fn(&Material);

	let (SHA, Bytes) = Scan::Tree::Directory(&Dir).expect("large tree");

	assert_eq!(SHA, Expected);

	assert_eq!(Bytes, (First.len() + Second.len()) as u64);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("large manifest"), Material);

	assert_eq!(
		Digest::Tree::Directory(&Dir).expect("digest tree"),
		(Expected, (First.len() + Second.len()) as u64)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
