//! # Lexeme::Test::Refusal::An_Unknown_Shape_Is_Refused_By_Name: unknown shape
//!
//! ## Contract
//!
//! - `Missing(Value)` is refused naming `Missing`.

#[test]
fn Fn() {

	let Why = Expand_Result("Missing(Value)").expect_err("refused");

	assert!(Why.contains("unknown shape `Missing`"), "{Why}");
}

use crate::Test::Support::Expand_Result::Fn as Expand_Result;
