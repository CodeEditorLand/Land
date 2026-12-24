//! # Eliminate::Test::Integration::NestedScope: single-use bindings inline in nested scopes
//!
//! ## Contract
//!
//! - `assert_eliminates_and_compiles(<Input>, <Expected>, <Preamble>,
//!   <Label>)`: the transform inlines inner and outer single-use bindings at
//!   their use sites in each scope and the result compiles.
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

/// Assert inner and outer single-use bindings are inlined in their own scopes.
#[test]
fn Fn() {
	crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn(
		r#"fn f() {
            let Outer = 99i32;
            {
                let Inner = 42i32;

                use_inner(Inner);
            }
            use_outer(Outer);
        }"#,
		r#"fn f() {
            { use_inner(42i32); }
            use_outer(99i32);
        }"#,
		"fn use_inner(_: i32) {} fn use_outer(_: i32) {}",
		"NestedScope__NestedScopeInlined",
	);
}
