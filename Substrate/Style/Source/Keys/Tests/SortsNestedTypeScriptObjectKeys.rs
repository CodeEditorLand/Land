//! # Style::Keys::Tests::SortsNestedTypeScriptObjectKeys: nested object sorting
//!
//! ## Contract
//!
//! - A nested TypeScript object is sorted at both levels.
//!
//! ## Limits
//!
//! - Two nested keys only.

#[test]
fn Fn() {

	assert_eq!(
		Script("const X = { b: { y: 1, x: 2 }, a: 3 };\n"),

		"const X = { a: 3, b: { x: 2, y: 1 } };\n"
	);
}

use super::Script::Fn as Script;
