//! # Eliminate::Test::Integration::TypeAnnotation: typed bindings inline with the type carried
//!
//! ## Contract
//!
//! - `TypeAnnotationKept` and `TypeAnnotatedArrayKept`: assert a typed `let`
//!   inlines with its annotation carried in a typed block `{ let Eliminated: T
//!   = init; Eliminated }`.
//! - `MUST` carry the annotation to the use site (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Proves only these two snippets; it does not prove every typed binding
//!   inlines where a typed block is legal.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` with an explicit scalar type annotation inlines with the
/// annotation carried.
#[test]
fn TypeAnnotationKept() {
	super::assert_eliminates(
		"fn f() { let X: i32 = 5; g(X); }",
		"fn f() { g({ let Eliminated: i32 = 5; Eliminated }); }",
	);
}

/// Assert a `let` with an array type annotation inlines with the annotation
/// carried.
#[test]
fn TypeAnnotatedArrayKept() {
	super::assert_eliminates(
		"fn f(B: &[u8]) { let Nonce: [u8; 4] = B[..4].try_into().unwrap(); \
		 use_nonce(Nonce); }",
		"fn f(B: &[u8]) { use_nonce({ let Eliminated: [u8; 4] = \
		 B[..4].try_into().unwrap(); Eliminated }); }",
	);
}
