//! # Eliminate::Test::Integration::MultiUseKept: multi-use bindings stay unchanged and compile
//!
//! ## Contract
//!
//! - `assert_unchanged_and_compiles(<Input>, <Preamble>, <Label>)`: the
//!   transform leaves each multi-use binding unchanged and the snippet
//!   compiles.
//! - `MUST` keep bindings read twice, mutated, read twice in one call, or read
//!   in both range bounds.
//!
//! ## Limits
//!
//! - Proves only these four snippets; the compile step is skipped when
//!   `SKIP_COMPILE=1`.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the four test functions share the Eliminate transform
//! fixture.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a value read by two calls is unchanged and compiles.
#[test]
fn MultiUseKept() {
	super::assert_unchanged_and_compiles(
		"fn f() { let X = 42i32; bar(X); baz(X); }",
		"fn bar(_: i32) {} fn baz(_: i32) {}",
		"MultiUseKept__MultiUseKept",
	);
}

/// Assert a mutated binding is unchanged and compiles.
#[test]
fn MutKept() {
	super::assert_unchanged_and_compiles(
		"fn f() { let mut X = 5i32; X += 1; println!(\"{}\", X); }",
		"",
		"MultiUseKept__MutKept",
	);
}

/// Assert a value passed twice to one call is unchanged and compiles.
#[test]
fn TwoUsesInSameCallKept() {
	super::assert_unchanged_and_compiles(
		"fn f() { let X = 7u32; double(X, X); }",
		"fn double(_: u32, _: u32) {}",
		"MultiUseKept__TwoUsesInSameCallKept",
	);
}

/// Assert a value read in both range bounds is unchanged and compiles.
#[test]
fn RangeDoubleBoundKept() {
	// StartPort is read in both bounds of `StartPort..StartPort + 100`.
	super::assert_unchanged_and_compiles(
		r#"fn f() -> u16 {
            let StartPort = 9000u16;
            for Port in StartPort..StartPort + 100 {
                if Port > 9050 { return Port; }
            }
            0
        }"#,
		"",
		"MultiUseKept__RangeDoubleBoundKept",
	);
}
