//! # Style::Blank::TypeScript::Tests::Separates_Statements: statement boundary
//!
//! ## Contract
//!
//! - A top-level statement ending in `;` earns a blank line before the next.
//!
//! ## Limits
//!
//! - Two declarations only.

#[test]
fn Fn() {

	assert_eq!(
		Transform("const A = 1;\nconst B = 2;\n"),

		"const A = 1;\n\nconst B = 2;\n"
	);
}

use crate::Blank::TypeScript::Transform::Fn as Transform;
