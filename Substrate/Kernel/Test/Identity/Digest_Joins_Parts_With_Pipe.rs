//! # Kernel::Test::Identity::Digest_Joins_Parts_With_Pipe: digest parts
//!
//! ## Contract
//!
//! - `DigestParts::Fn(<Parts>)` joins parts with `|` and digests that text.

use Kernel::Identity;

#[test]
fn Fn() {
	assert_eq!(Identity::DigestParts::Fn(&["a", "b"]), Identity::DigestOf::Fn("a|b"));
}
