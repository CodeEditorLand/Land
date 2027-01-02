//! # Hosted::Test::Scan::File::LargeFileDigestStreamsThroughBoundedChunks: large
//! and empty file digest through bounded streaming
//!
//! ## Contract
//!
//! - `Scan::File::Digest` on a 200,000-byte multi-chunk file and on an empty
//!   file MUST equal `Hosted::Digest::Bytes` and the byte length, and MUST
//!   agree with `Hosted::Digest::Stream::Read` and `Hosted::Digest::File::Fn`.

/// Large and empty files digest through the streaming path with the same
/// digest and byte length.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedScanLarge");

	let File = Root.join("large.bin");

	let Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 31) % 251) as u8).collect();

	std::fs::write(&File, &Bytes).unwrap();

	let Expected = Digest::Bytes::Fn(&Bytes);

	let (SHA, Size) = Scan::File::Digest(&File).expect("large digest");

	assert_eq!(SHA, Expected);

	assert_eq!(Size, Bytes.len() as u64);

	assert_eq!(
		Digest::Stream::Read(&File).expect("stream read"),
		(Expected.clone(), Bytes.len() as u64)
	);

	assert_eq!(Digest::File::Fn(&File).expect("digest file"), Expected);

	let Empty = Root.join("empty.bin");

	std::fs::write(&Empty, b"").unwrap();

	assert_eq!(
		Scan::File::Digest(&Empty).expect("empty digest"),
		(Digest::Bytes::Fn(b""), 0)
	);

	assert_eq!(
		Digest::Stream::Read(&Empty).expect("empty stream read"),
		(Digest::Bytes::Fn(b""), 0)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
