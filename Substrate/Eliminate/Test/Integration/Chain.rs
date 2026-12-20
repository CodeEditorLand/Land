//! # Eliminate::Test::Integration::Chain: chained bindings collapse
//!
//! ## Contract
//!
//! - `ChainInline`: assert `let A = 1u32; let B = A; g(B);` becomes `g(1u32);`
//!   and compiles.
//! - `ChainOfThreeInlined`: assert a three-binding chain becomes
//!   `use_it(1u32);` and compiles.
//! - `MUST` collapse chained single-use bindings across multiple passes
//!   (mechanism: `assert_eliminates_and_compiles`).
//!
//! ## Limits
//!
//! - Does not test a chain with more than three bindings.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a two-binding chain collapses to the original constant.
#[test]
fn ChainInline() {
	super::assert_eliminates_and_compiles(
		"fn f() { let A = 1u32; let B = A; g(B); }",
		"fn f() { g(1u32); }",
		"fn g(_: u32) {}",
		"Chain__ChainInline",
	);
}

/// Assert a three-binding chain collapses to the original constant.
#[test]
fn ChainOfThreeInlined() {
	super::assert_eliminates_and_compiles(
		"fn f() { let A = 1u32; let B = A; let C = B; use_it(C); }",
		"fn f() { use_it(1u32); }",
		"fn use_it(_: u32) {}",
		"Chain__ChainOfThreeInlined",
	);
}
