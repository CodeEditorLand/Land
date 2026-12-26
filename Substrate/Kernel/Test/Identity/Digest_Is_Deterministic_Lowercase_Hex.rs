//! # Kernel::Test::Identity::Digest_Is_Deterministic_Lowercase_Hex: digest
//!
//! ## Contract
//!
//! - `DigestOf::Fn(<Text>)` is deterministic and a 64-character lowercase hex
//!   string.

#[test]
fn Fn() {

	let A = Identity::DigestOf::Fn("hello");

	assert_eq!(A, Identity::DigestOf::Fn("hello"));

	assert_eq!(A.len(), 64);

	assert!(
		A.chars()
			.all(|Each| Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase())
	);
}

use Kernel::Identity;
