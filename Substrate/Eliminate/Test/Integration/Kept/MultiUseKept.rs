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

//! Schema index: declares the test leaves under `MultiUseKept/`; each leaf owns
//! one test.
#[path = "MultiUseKept/MultiUseKept.rs"]
pub mod MultiUseKept;

#[path = "MultiUseKept/MutKept.rs"]
pub mod MutKept;

#[path = "MultiUseKept/TwoUsesInSameCallKept.rs"]
pub mod TwoUsesInSameCallKept;

#[path = "MultiUseKept/RangeDoubleBoundKept.rs"]
pub mod RangeDoubleBoundKept;
