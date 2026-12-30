//! # Style::Keys::Tests::SortsTypeScriptObjectKeys: flat object sorting
//!
//! ## Contract
//!
//! - A flat TypeScript object is sorted by key.
//!
//! ## Limits
//!
//! - Two keys only.

#[test]
fn Fn() {

	assert_eq!(
		Script("const X = { b: 1, a: 2 };\n"),

		"const X = { a: 2, b: 1 };\n"
	);
}

use super::Script::Fn as Script;
