//! # Eliminate::Test::Integration::MtimeChain: method-chain and multi-use expressions stay unchanged
//!
//! ## Contract
//!
//! - `assert_unchanged(<Input>)`: the Eliminate transform returns no
//!   replacement for a `let` bound to a method chain used as a struct field.
//! - `assert_unchanged_and_compiles(<Input>, <Preamble>, <Label>)`: the
//!   transform leaves the struct-literal snippet unchanged and it compiles.
//! - `MUST` keep the `MtimeChainIntoStructField` and `MultiUseDataKept`
//!   snippets unchanged because neither initialiser is a plain name.
//!
//! ## Limits
//!
//! - Proves only these two snippets; the compile step is skipped when
//!   `SKIP_COMPILE=1`.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the two test functions share the Eliminate transform
//! fixture.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` bound to a method chain used in a struct literal is
/// unchanged.
#[test]
fn MtimeChainIntoStructField() {
	super::assert_unchanged(
		r#"fn stat(data: &[u64]) -> Report {
            let MTime = data
                .iter()
                .copied()
                .filter(|x| *x > 0)
                .max()
                .unwrap_or(0);
            Report {
                count: data.len() as u64,
                mtime: MTime,
            }
        }"#,
	);
}

/// Assert a struct literal with three iterator chains is unchanged and
/// compiles.
#[test]
fn MultiUseDataKept() {
	super::assert_unchanged_and_compiles(
		r#"fn stat2(data: &[u64]) -> Report2 {
            Report2 {
                count: data.len() as u64,
                max:   data.iter().copied().max().unwrap_or(0),
                sum:   data.iter().copied().sum(),
            }
        }"#,
		"struct Report2 { count: u64, max: u64, sum: u64 }",
		"MtimeChain__MultiUseDataKept",
	);
}
