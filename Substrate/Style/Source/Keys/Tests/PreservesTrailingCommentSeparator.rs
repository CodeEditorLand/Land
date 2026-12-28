//! # Style::Keys::Tests::PreservesTrailingCommentSeparator: trailing comment separators
//!
//! ## Contract
//!
//! - A same-line trailing comment moves with its key without taking the comma
//!   out of its slot.
//!
//! ## Limits
//!
//! - One flat TypeScript object only.

#[test]
fn Fn() {

	assert_eq!(
		Script(
			"const S = {\n  alpha: null, zeta: null, // trailing\n  beta: \
			 null, gamma: null,\n};\n"
		),

		"const S = {\n  alpha: null, beta: null,\n  gamma: null, zeta: null, \
		 // trailing\n};\n"
	);
}

use super::Script::Fn as Script;
