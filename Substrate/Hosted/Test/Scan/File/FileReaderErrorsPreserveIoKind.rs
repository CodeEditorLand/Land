//! # Hosted::Test::Scan::File::FileReaderErrorsPreserveIoKind: reader errors
//! preserve the IO error kind
//!
//! ## Contract
//!
//! - `Scan::File::{Digest, Text, Parsed}` MUST report a missing file through
//!   `Result` with `std::io::ErrorKind::NotFound`.
//! - `Scan::File::Text` and `Scan::File::Parsed` MUST report invalid UTF-8
//!   through `Result` with `std::io::ErrorKind::InvalidData`.

/// `Scan::File` readers preserve `NotFound` and `InvalidData` IO error kinds.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanReaderErrors");

	let Missing = Root.join("missing.txt");

	let Err(Digest_Error) = Scan::File::Digest(&Missing) else {
		panic!("missing digest must fail");
	};

	assert_eq!(Digest_Error.kind(), std::io::ErrorKind::NotFound);

	let Err(Text_Error) = Scan::File::Text(&Missing) else {
		panic!("missing text must fail");
	};

	assert_eq!(Text_Error.kind(), std::io::ErrorKind::NotFound);

	let Err(Parsed_Error) = Scan::File::Parsed::<String>(
		"scan-test-reader-errors",
		&Missing,
		|_| panic!("missing file must not parse"),
	) else {
		panic!("missing parsed must fail");
	};

	assert_eq!(Parsed_Error.kind(), std::io::ErrorKind::NotFound);

	let Invalid = Root.join("invalid.bin");

	std::fs::write(&Invalid, [0xFFu8, 0xFE]).unwrap();

	let Text_Error = Scan::File::Text(&Invalid).expect_err("invalid utf8 text");

	assert_eq!(Text_Error.kind(), std::io::ErrorKind::InvalidData);

	let Parsed_Error = Scan::File::Parsed::<String>(
		"scan-test-reader-errors",
		&Invalid,
		|_| panic!("invalid utf8 must not parse"),
	)
	.expect_err("invalid utf8 parsed");

	assert_eq!(Parsed_Error.kind(), std::io::ErrorKind::InvalidData);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
