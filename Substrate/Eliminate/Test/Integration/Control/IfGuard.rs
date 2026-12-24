//! # Eliminate::Test::Integration::IfGuard: call initialisers inline into if guards
//!
//! ## Contract
//!
//! - `InlineIntoIfGuard`: assert an `await`/call initialiser feeding an `if`
//!   condition is inlined into the condition.
//! - `MUST` inline it when the read is evaluated first (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Does not compile the snippet; the assertion is textual only.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert an `await`/call initialiser feeding an `if` condition inlines.
#[test]
fn InlineIntoIfGuard() {
	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"async fn f(val: u32) -> Result<(), String> {
            let Status = check(val).await.map_err(|e: String| e)?;
            if Status {
                Ok(())
            } else {
                Err("failed".into())
            }
        }"#,
		r#"async fn f(val: u32) -> Result<(), String> {
            if check(val).await.map_err(|e: String| e)? {
                Ok(())
            } else {
                Err("failed".into())
            }
        }"#,
	);
}
