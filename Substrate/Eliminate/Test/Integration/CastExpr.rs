//! # Eliminate::Test::Integration::CastExpr: cast initialisers inline
//!
//! ## Contract
//!
//! - `CastExprInlined`: assert `let Code = 42u64 as i32; app_exit(Code);`
//!   becomes `app_exit(42u64 as i32);`.
//! - `CastExprNeedsParen`: assert `let X = 10u64 as u16; let _ = X + 1;`
//!   becomes `let _ = (10u64 as u16) + 1;`.
//! - `MUST` inline a cast-expression initialiser into the following statement
//!   and parenthesise it in an operand position (mechanism:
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

/// Assert a cast initialiser passed to a call is inlined.
#[test]
fn CastExprInlined() {
	super::assert_eliminates(
		"fn f() { let Code = 42u64 as i32; app_exit(Code); }",
		"fn f() { app_exit(42u64 as i32); }",
	);
}

/// Assert a cast initialiser used in an addition is parenthesised.
#[test]
fn CastExprNeedsParen() {
	super::assert_eliminates(
		"fn f() { let X = 10u64 as u16; let _ = X + 1; }",
		"fn f() { let _ = (10u64 as u16) + 1; }",
	);
}
