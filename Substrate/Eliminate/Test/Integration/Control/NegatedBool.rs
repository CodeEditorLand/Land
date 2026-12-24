//! # Eliminate::Test::Integration::NegatedBool: call initialisers inline into negated guards
//!
//! ## Contract
//!
//! - `NegatedBoolGuardInlined`: assert a `let` bound to a method call guarded
//!   by `!` inlines into the guard.
//! - `MUST` inline it when the read is evaluated first (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Proves only this snippet; it does not prove the transform inlines every
//!   negated guard elsewhere.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` bound to a call and tested with `!` inlines.
#[test]
fn NegatedBoolGuardInlined() {
	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"fn f(Scheme: &str) -> Result<(), String> {
            let IsKnown = ALLOWED.contains(&Scheme);
            if !IsKnown {
                return Err("unknown scheme".into());
            }
            Ok(())
        }"#,
		r#"fn f(Scheme: &str) -> Result<(), String> {
            if !ALLOWED.contains(&Scheme) {
                return Err("unknown scheme".into());
            }
            Ok(())
        }"#,
	);
}
