//! # Factory::Test::Library::Shape::Nested_Lexeme_Expands_To_Fixpoint: nested calls
//!
//! ## Contract
//!
//! - A lexeme call nested inside another expands to the fixpoint.

use crate::Support::Expand_Only::Fn as Expand_Only;
use crate::Support::Has::Fn as Has;

#[test]
fn Fn() {
	let Out = Expand_Only(r#"fn f() -> i32 { T!(Or(T!(Or(Some(1), 0)), 2)) }"#);

	assert!(!Out.contains("T!("), "{Out}");

	assert!(Has(&Out, "((Some(1)).unwrap_or(0)).unwrap_or(2)"), "{Out}");
}
