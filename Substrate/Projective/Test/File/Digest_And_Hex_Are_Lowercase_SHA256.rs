//! # Projective::Test::File::Digest_And_Hex_Are_Lowercase_SHA256: digest and hex
//!
//! ## Contract
//!
//! - `Digest_Of::Fn` MUST return the lowercase SHA-256 hex of its text;
//!   `Hex::Fn` MUST return lowercase zero-padded hex.
//!
//! ## Limits
//!
//! - Two digests and two hex samples only.

#[test]
fn Fn() {
	assert_eq!(
		Digest_Of(""),
		"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
	);

	assert_eq!(
		Digest_Of("abc"),
		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);

	assert_eq!(Hex(&[]), "");

	assert_eq!(Hex(&[0x00, 0x0A, 0xFF]), "000aff");
}

use Projective::File::Digest_Of::Fn as Digest_Of;

use Projective::File::Hex::Fn as Hex;
