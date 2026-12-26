//! # Factory::Test::Expand::Report::Digest_Of_Delegates_To_Backplane: digest delegation
//!
//! ## Contract
//!
//! - `Report::DigestOf::Fn` equals the backplane `Graph::Fold::Digest_Of::Fn`
//!   and yields the known SHA-256 hex values.

#[test]
fn Fn() {

	assert_eq!(
		Report::DigestOf::Fn("abc"),

		Compositional::Graph::Fold::Digest_Of::Fn("abc")
	);

	assert_eq!(
		Report::DigestOf::Fn(""),

		Compositional::Graph::Fold::Digest_Of::Fn("")
	);

	assert_eq!(
		Report::DigestOf::Fn("abc"),

		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);

	assert_eq!(
		Report::DigestOf::Fn(""),

		"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
	);

	assert!(Hex64(&Report::DigestOf::Fn("abc")));

	assert_ne!(Report::DigestOf::Fn("abc"), Report::DigestOf::Fn("abd"));
}

use Factory::Report;

use crate::Support::Hex64::Fn as Hex64;
