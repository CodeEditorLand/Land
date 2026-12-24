//! # Eliminate::Test::Integration::BlockIntoIfLet: block initialisers inline
//!
//! ## Contract
//!
//! - `BlockExprIntoIfLetScrutinee`: assert a block-expression initialiser
//!   feeding an `if let` scrutinee is inlined into the scrutinee.
//! - `MUST` inline a block-expression initialiser into the following statement
//!   when it is evaluated first (mechanism: `assert_eliminates`).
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

/// Assert a block-expression initialiser into an `if let` scrutinee inlines.
#[test]
fn BlockExprIntoIfLetScrutinee() {
	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"fn f(key: &str) -> Option<String> {
            let MaybePrimary = {
                let v = vec!["alpha".to_string(), "beta".to_string()];

                v.iter().find(|s| s.as_str() == key).cloned()
            };
            if let Some(PrimaryHandle) = MaybePrimary {
                Some(PrimaryHandle)
            } else {
                None
            }
        }"#,
		r#"fn f(key: &str) -> Option<String> {
            if let Some(PrimaryHandle) = {
                let v = vec!["alpha".to_string(), "beta".to_string()];

                v.iter().find(|s| s.as_str() == key).cloned()
            } {
                Some(PrimaryHandle)
            } else {
                None
            }
        }"#,
	);
}
