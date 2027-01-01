//! # Style::Blank::TypeScript::Tests::Ignores_String_Delimiters: string spans
//!
//! ## Contract
//!
//! - A delimiter inside a string literal does not move the brace depth.
//!
//! ## Limits
//!
//! - One string literal only.

#[test]
fn Fn() {

	assert_eq!(
		Transform("const A = \"}\";\nconst B = 2;\n"),

		"const A = \"}\";\n\nconst B = 2;\n"
	);
}

use crate::Blank::TypeScript::Transform::Fn as Transform;
