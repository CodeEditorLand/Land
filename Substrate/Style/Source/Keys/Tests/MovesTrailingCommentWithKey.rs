//! # Style::Keys::Tests::MovesTrailingCommentWithKey: trailing line comments
//!
//! ## Contract
//!
//! - A same-line trailing line comment moves with its key and keeps the next
//!   entry on a new line.
//!
//! ## Limits
//!
//! - One flat TypeScript object only.

#[test]
fn Fn() {

	assert_eq!(
		Script("const X = { a: 1, z: 2, m: 3 // note\n};\n"),

		"const X = { a: 1, m: 3, // note\n z: 2\n};\n"
	);
}

use super::Script::Fn as Script;
