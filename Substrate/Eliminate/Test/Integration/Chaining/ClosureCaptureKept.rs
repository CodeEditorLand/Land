//! # Eliminate::Test::Integration::ClosureCaptureKept: closure values inline, captures stay
//!
//! ## Contract
//!
//! - `ClosureCaptureKept`: assert the literal capture and the single-use
//!   closure binding both inline into the call.
//! - `PreCloneClosureValueInlined`: assert the result binding inlines while the
//!   captured local stays outside the closure body.
//! - `MUST` keep a captured impure binding out of a closure body (mechanism:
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

//! Schema index: declares the test leaves under `ClosureCaptureKept/`; each
//! leaf owns one test.
#[path = "ClosureCaptureKept/ClosureCaptureKept.rs"]
pub mod ClosureCaptureKept;

#[path = "ClosureCaptureKept/PreCloneClosureValueInlined.rs"]
pub mod PreCloneClosureValueInlined;
