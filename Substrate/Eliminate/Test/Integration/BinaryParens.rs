//! # Eliminate::Test::Integration::BinaryParens: binary initialisers inline with parens
//!
//! ## Contract
//!
//! - `BinaryExprParens`: assert `let X = A + B; let _ = Y * X;` becomes `let _
//!   = Y * (A + B);`.
//! - `BinaryExprNoParensInFnArg`: assert `let X = A + B; foo(X);` becomes
//!   `foo(A + B);`.
//! - `MUST` inline a binary-expression initialiser into the statement that
//!   follows and parenthesise it where precedence requires (mechanism:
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

/// Assert a binary initialiser is inlined with parentheses in a product.
#[test]
fn BinaryExprParens() {
	super::assert_eliminates(
		"fn f() { let X = A + B; let _ = Y * X; }",
		"fn f() { let _ = Y * (A + B); }",
	);
}

/// Assert a binary initialiser is inlined without parentheses as an argument.
#[test]
fn BinaryExprNoParensInFnArg() {
	super::assert_eliminates(
		"fn f() { let X = A + B; foo(X); }",
		"fn f() { foo(A + B); }",
	);
}
