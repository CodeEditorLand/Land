//! # Lexeme::Test::Refusal::An_Unknown_Atom_In_A_Pipe_Is_Refused: unknown atom
//!
//! ## Contract
//!
//! - `Param |> Missing()` is refused naming `Missing`.

#[test]
fn Fn() {

	let Why = Expand_Result("Param |> Missing()").expect_err("refused");

	assert!(Why.contains("unknown atom or shape `Missing`"), "{Why}");
}

use crate::Test::Support::Expand_Result::Fn as Expand_Result;
