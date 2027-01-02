//! Hosted::Test::Scan::File::DigestDerivesFromCachedTextAndTextRefusesInvalidUTF8: digest derives from cached text and invalid UTF-8 is refused
//!
//! ## Contract
//!
//! - `Scan::File::Digest` after `Scan::File::Text` MUST derive the SHA-256
//!   from cached text without rereading the file and MUST count a process
//!   hit.
//! - `Scan::File::Digest` MUST accept non-UTF-8 bytes, while
//!   `Scan::File::Text` and `Scan::File::Parsed` MUST refuse invalid UTF-8
//!   through `Result` before invoking the parser and MUST succeed once the
//!   file becomes valid.

/// `Scan::File::Text` caches text for digest derivation and refuses invalid
/// UTF-8 without poisoning the cache.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanTextDigest");

	let File = Root.join("text.txt");

	std::fs::write(&File, "alpha").unwrap();

	let Text = Scan::File::Text(&File).expect("text");

	assert_eq!(&*Text, "alpha");

	// Digest after Text derives the hash from the cached text without reading
	// the file again, and still reports a process hit.
	let Before = Scan::Metrics::Snapshot();

	let (SHA, Bytes) = Scan::File::Digest(&File).expect("digest from text");

	assert_eq!(SHA, Digest::Bytes::Fn(b"alpha"));

	assert_eq!(Bytes, 5);

	assert!(Scan::Metrics::Snapshot().File_Hits > Before.File_Hits);

	// Raw digest accepts bytes that are not UTF-8; Text and Parsed refuse them
	// without invoking the parser or poisoning the cache.
	let Invalid = Root.join("invalid.bin");

	std::fs::write(&Invalid, [0xFFu8, 0xFE, 0xFD]).unwrap();

	let (Raw_SHA, Raw_Bytes) =
		Scan::File::Digest(&Invalid).expect("raw digest");

	assert_eq!(Raw_SHA, Digest::Bytes::Fn(&[0xFFu8, 0xFE, 0xFD]));

	assert_eq!(Raw_Bytes, 3);

	let Before_Text = Scan::Metrics::Snapshot();

	assert!(Scan::File::Text(&Invalid).is_err());

	assert!(Scan::Metrics::Snapshot().Text_Misses > Before_Text.Text_Misses);

	let Before_Parsed = Scan::Metrics::Snapshot();

	assert!(
		Scan::File::Parsed::<String>(
			"scan-test-invalid-utf8",
			&Invalid,
			|_| panic!("invalid UTF-8 must fail before parsing"),
		)
		.is_err()
	);

	assert!(
		Scan::Metrics::Snapshot().Parsed_Misses > Before_Parsed.Parsed_Misses
	);

	std::fs::write(&Invalid, "now-valid").unwrap();

	assert_eq!(&*Scan::File::Text(&Invalid).expect("valid text"), "now-valid");

	let Parsed = Scan::File::Parsed::<String>(
		"scan-test-invalid-utf8",
		&Invalid,
		|Text| Text.to_string(),
	)
	.expect("valid parse");

	assert_eq!(&*Parsed, "now-valid");

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
