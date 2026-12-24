//! # Eliminate::Test::Integration::LoopURI: method-call initialisers inline into if let
//!
//! ## Contract
//!
//! - `LoopURIIntoIfLetParse`: assert a method-call initialiser feeding an `if
//!   let` inside a `for` loop is inlined into the scrutinee.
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

/// Assert a method-call initialiser feeding an `if let` in a loop inlines.
#[test]
fn LoopURIIntoIfLetParse() {
	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"fn f(additions: &[String], folders: &mut Vec<String>) {
            for addition in additions {
                let URI = addition.as_str();

                if let Some(Parsed) = URI.strip_prefix("file://") {
                    folders.push(Parsed.to_string());
                }
            }
        }"#,
		r#"fn f(additions: &[String], folders: &mut Vec<String>) {
            for addition in additions {
                if let Some(Parsed) = addition.as_str().strip_prefix("file://") {
                    folders.push(Parsed.to_string());
                }
            }
        }"#,
	);
}
