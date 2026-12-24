//! # Factory::Test::Library::Shape::Qualified_Lexeme_Path_Expands: qualified path
//!
//! ## Contract
//!
//! - A qualified `Lexeme::T!` call expands and the `Lexeme` path is removed.

#[test]
fn Fn() {
	let Out = Expand_Only(r#"fn f() -> i32 { Lexeme::T!(Or(Some(1), 0)) }"#);

	assert!(!Out.contains("T!("), "{Out}");

	assert!(!Out.contains("Lexeme"), "{Out}");

	assert!(Has(&Out, "(Some(1)).unwrap_or(0)"), "{Out}");
}

use crate::Support::Expand_Only::Fn as Expand_Only;
use crate::Support::Has::Fn as Has;
