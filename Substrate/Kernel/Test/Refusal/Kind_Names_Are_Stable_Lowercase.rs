//! # Kernel::Test::Refusal::Kind_Names_Are_Stable_Lowercase: kind names
//!
//! ## Contract
//!
//! - `Kind::Name()` returns `missing`, `invalid`, `conflict` and `unsupported`.

#[test]
fn Fn() {

	assert_eq!(Kind::Missing.Name(), "missing");

	assert_eq!(Kind::Invalid.Name(), "invalid");

	assert_eq!(Kind::Conflict.Name(), "conflict");

	assert_eq!(Kind::Unsupported.Name(), "unsupported");
}

use Kernel::Refusal::Kind::RefusalKindEnum as Kind;
