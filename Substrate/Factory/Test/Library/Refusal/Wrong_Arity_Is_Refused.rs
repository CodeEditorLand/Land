//! # Factory::Test::Library::Refusal::Wrong_Arity_Is_Refused: wrong arity
//!
//! ## Contract
//!
//! - A wrong argument count MUST be refused naming the expected count.

#[test]
fn Fn() {

	let Why = Expand::Entry::Fn(
		"fn f(P:&serde_json::Value) { let _ = T!(Texted(P, \"k\")); }",

		&[],

		"test.rs",
	)
	.expect_err("wrong arity must refuse");

	assert!(Why.contains("expects 3 arguments"), "{Why}");
}

use Factory::Expand;
