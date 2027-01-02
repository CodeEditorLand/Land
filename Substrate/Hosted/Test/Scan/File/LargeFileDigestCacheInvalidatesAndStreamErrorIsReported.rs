//! # Hosted::Test::Scan::File::LargeFileDigestCacheInvalidatesAndStreamErrorIsReported: large-file digest cache invalidation and stream error reporting
//!
//! ## Contract
//!
//! - `Scan::File::Digest` MUST return the same digest for an unchanged
//!   200,000-byte file and a new digest after its content changes;
//!   `Hosted::Digest::Stream::Read` MUST report a missing path through
//!   `Result`.

/// A cached large-file digest survives an unchanged read, invalidates on
/// change, and a missing stream read errors.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedScanLargeCache");

	let File = Root.join("large-cache.bin");

	let mut Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 23) % 251) as u8).collect();

	std::fs::write(&File, &Bytes).unwrap();

	let (First, Size) = Scan::File::Digest(&File).expect("first digest");

	assert_eq!(First, Digest::Bytes::Fn(&Bytes));

	assert_eq!(Size, Bytes.len() as u64);

	let (Cached, _) = Scan::File::Digest(&File).expect("cached digest");

	assert_eq!(Cached, First);

	Bytes.push(0x01);

	std::fs::write(&File, &Bytes).unwrap();

	let (Changed, _) = Scan::File::Digest(&File).expect("changed digest");

	assert_eq!(Changed, Digest::Bytes::Fn(&Bytes));

	assert_ne!(Changed, First);

	assert!(Digest::Stream::Read(&Root.join("missing-large.bin")).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
