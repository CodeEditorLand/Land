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

//! Schema index: declares the test leaves under `StructLiteral/`; each leaf
//! owns one test.
#[path = "StructLiteral/StructInlined.rs"]
pub mod StructInlined;

#[path = "StructLiteral/StructFieldsInlined.rs"]
pub mod StructFieldsInlined;
