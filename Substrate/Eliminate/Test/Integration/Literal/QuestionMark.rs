//! # Eliminate::Test::Integration::QuestionMark: `?` initialisers inline
//!
//! ## Contract
//!
//! - `QuestionMarkInlined`: assert a `let` bound to a `map_err` call ending in
//!   `?` inlines into the call that reads it.
//! - `MUST` inline it when the read is evaluated first (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Proves only this snippet; it does not prove the transform inlines every
//!   `?` expression elsewhere.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` bound to a `map_err` call with `?` inlines.
#[test]
fn QuestionMarkInlined() {
	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"
            async fn f() -> Result<(), String> {
                let X = foo().map_err(|e: String| e)?;

                bar(X);

                Ok(())
            }
        "#,
		r#"
            async fn f() -> Result<(), String> {
                bar(foo().map_err(|e: String| e)?);

                Ok(())
            }
        "#,
	);
}
