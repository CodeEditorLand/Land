//! # Factory::Test::Library::Refusal::Unknown_Shape_Is_Refused_By_Name: unknown shape
//!
//! ## Contract
//!
//! - An unknown shape MUST be refused naming the shape.

#[test]
fn Fn() {

	let Why = Expand::Entry::Fn(
		"fn f() { let _ = T!(Missing(Value)); }",

		&[],

		"test.rs",
	)
	.expect_err("unknown shape must refuse");

	assert!(Why.contains("unknown shape"), "{Why}");

	assert!(Why.contains("Missing"), "{Why}");
}

use Factory::Expand;
