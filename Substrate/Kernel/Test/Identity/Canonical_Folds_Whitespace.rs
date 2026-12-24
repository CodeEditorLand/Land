//! # Kernel::Test::Identity::Canonical_Folds_Whitespace: canonical text
//!
//! ## Contract
//!
//! - `Canonical::Fn(<Text>)` folds tabs, newlines and carriage returns to
//!   single spaces.

use Kernel::Identity;

#[test]
fn Fn() {
	assert_eq!(Identity::Canonical::Fn("a\tb\nc\rd"), "a b c d");
}
