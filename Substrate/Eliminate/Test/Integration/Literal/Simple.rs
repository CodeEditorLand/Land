//! # Eliminate::Test::Integration::Simple: literal inlined at its single use site
//!
//! ## Contract
//!
//! - `assert_eliminates_and_compiles(<Input>, <Expected>, <Preamble>,
//!   <Label>)`: the transform inlines a plain literal binding at its single use
//!   site and the result compiles.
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

/// Assert a single-use literal binding is inlined into the tail expression.
#[test]
fn Fn() {
	crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn(
		r#"fn f() -> i32 { let X = 5; X }"#,
		r#"fn f() -> i32 { 5 }"#,
		"",
		"Simple__SimpleInline",
	);
}
