//! # Eliminate::Test::Integration::ClosureCaptureKept: closure values inline, captures stay
//!
//! ## Contract
//!
//! - `ClosureCaptureKept`: assert the literal capture and the single-use
//!   closure binding both inline into the call.
//! - `PreCloneClosureValueInlined`: assert the result binding inlines while the
//!   captured local stays outside the closure body.
//! - `MUST` keep a captured impure binding out of a closure body (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Does not compile these snippets; the assertions are textual only.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a literal capture and the closure binding inline into the call.
#[test]
fn ClosureCaptureKept() {
	super::assert_eliminates(
		"fn f() { let X = 42i32; let F = move || X; call(F); }",
		"fn f() { call(move || 42i32); }",
	);
}

/// Assert the result binding inlines while the captured local stays put.
#[test]
fn PreCloneClosureValueInlined() {
	super::assert_eliminates(
		r#"fn f(val: i32) -> i32 {
            let Clone = val.wrapping_add(1);
            let Result = (move || Clone)();
            Result
        }"#,
		r#"fn f(val: i32) -> i32 {
            let Clone = val.wrapping_add(1);
            (move || Clone)()
        }"#,
	);
}
