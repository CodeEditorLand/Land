//! # Lexeme::Test::Refusal::A_Wrong_Argument_Count_Is_Refused: wrong arity
//!
//! ## Contract
//!
//! - `Texted(Param, "key")` is refused naming the expected three arguments.

#[test]
fn Fn() {

	let Why = Expand_Result(r#"Texted(Param, "key")"#).expect_err("refused");

	assert!(Why.contains("expects 3 arguments, got 2"), "{Why}");
}

use crate::Test::Support::Expand_Result::Fn as Expand_Result;
