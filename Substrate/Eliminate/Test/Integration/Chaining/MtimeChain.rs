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

//! Schema index: declares the test leaves under `MtimeChain/`; each leaf owns
//! one test.
#[path = "MtimeChain/MtimeChainIntoStructField.rs"]
pub mod MtimeChainIntoStructField;

#[path = "MtimeChain/MultiUseDataKept.rs"]
pub mod MultiUseDataKept;
