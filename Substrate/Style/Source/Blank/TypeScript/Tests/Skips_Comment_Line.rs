//! # Style::Blank::TypeScript::Tests::Skips_Comment_Line: comment lines
//!
//! ## Contract
//!
//! - A comment line is not a statement and earns no blank line.
//!
//! ## Limits
//!
//! - One comment line only.

#[test]
fn Fn() {

	let Source = "// note\nconst A = 1;\n";

	assert_eq!(Transform(Source), Source);
}

use crate::Blank::TypeScript::Transform::Fn as Transform;
