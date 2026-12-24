//! # Eliminate::Test::Integration::ClosureLocal: closure-local initialisers inline
//!
//! ## Contract
//!
//! - `ClosureLocalBindingsInlined`: assert call, method-call and macro
//!   initialisers inside a closure body all inline into the struct literal.
//! - `MUST` inline them when the read is evaluated first and earlier fields
//!   mention none of their free variables (mechanism: `assert_eliminates`).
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

/// Assert call, method-call and macro initialisers in a closure inline.
#[test]
fn ClosureLocalBindingsInlined() {
	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"fn f(items: &[u32]) -> Vec<Item> {
            items
                .iter()
                .map(|val| {
                    let Handle = val.to_string();

                    let Label = format!("item-{}", val);

                    Item { handle: Handle, label: Label }
                })
                .collect()
        }"#,
		r#"fn f(items: &[u32]) -> Vec<Item> {
            items
                .iter()
                .map(|val| {
                    let Label = format!("item-{}", val);
                    Item { handle: val.to_string(), label: Label }
                })
                .collect()
        }"#,
	);
}
