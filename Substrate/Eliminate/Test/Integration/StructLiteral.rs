//! # Eliminate::Test::Integration::StructLiteral: struct-literal and operator initialisers inline
//!
//! ## Contract
//!
//! - `StructInlined` and `StructFieldsInlined`: assert a `let` bound to a
//!   struct literal or a binary expression inlines into the following
//!   statement; both fields inline once the earlier field's collision is
//!   order-aware.
//! - `MUST` inline them when the read is evaluated first (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Proves only these two snippets; it does not prove the transform inlines
//!   every struct field expression elsewhere.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` bound to a struct literal inlines.
#[test]
fn StructInlined() {
	super::assert_eliminates(
		"fn f() { let Opts = MyOpts { a: 1u32, b: 2u32 }; call(Opts); }",
		"fn f() { call(MyOpts { a: 1u32, b: 2u32 }); }",
	);
}

/// Assert `let` bindings bound to binary expressions used in struct fields
/// inline.
#[test]
fn StructFieldsInlined() {
	super::assert_eliminates(
		r#"fn make(n: u32) -> Point {
            let X = n * 2;
            let Y = n + 1;
            Point { x: X, y: Y }
        }"#,
		r#"fn make(n: u32) -> Point {
            Point { x: n * 2, y: n + 1 }
        }"#,
	);
}
