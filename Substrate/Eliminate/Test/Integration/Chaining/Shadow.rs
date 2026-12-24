//! # Eliminate::Test::Integration::Shadow: shadowed bindings inline independently
//!
//! ## Contract
//!
//! - `assert_eliminates_and_compiles(<Input>, <Expected>, <Preamble>,
//!   <Label>)`: the transform inlines each shadowed single-use binding at its
//!   own use site and the result compiles.
//!
//! ## Limits
//!
//! - Proves only this snippet; the compile step is skipped when
//!   `SKIP_COMPILE=1`.
//! - Nothing at this level: an assertion failure fails the test.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert two shadowed bindings are each inlined at their respective uses.
#[test]
fn Fn() {
	// Call `f2` rather than `f` so the snippet has no recursive self-call.
	crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn(
		"fn f() { let X = 1i32; f2(X); let X = 2i32; g(X); }",
		"fn f() { f2(1i32); g(2i32); }",
		"fn f2(_: i32) {} fn g(_: i32) {}",
		"Shadow__ShadowFirstThenInline",
	);
}
