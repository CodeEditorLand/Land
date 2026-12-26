//! # Kernel::Test::Identity::Verify_Accepts_Only_The_Matching_Text: verify
//!
//! ## Contract
//!
//! - `Verify::Fn(<Text>, &<Digest>)` accepts only the matching digest.

#[test]
fn Fn() {

	let D = Identity::DigestOf::Fn("x");

	assert!(Identity::Verify::Fn("x", &D));

	assert!(!Identity::Verify::Fn("y", &D));
}

use Kernel::Identity;
