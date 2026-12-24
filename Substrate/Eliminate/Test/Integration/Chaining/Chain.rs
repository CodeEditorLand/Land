//! # Eliminate::Test::Integration::Chain: chained bindings collapse
//!
//! ## Contract
//!
//! - `ChainInline`: assert `let A = 1u32; let B = A; g(B);` becomes `g(1u32);`
//!   and compiles.
//! - `ChainOfThreeInlined`: assert a three-binding chain becomes
//!   `use_it(1u32);` and compiles.
//! - `MUST` collapse chained single-use bindings across multiple passes
//!   (mechanism: `assert_eliminates_and_compiles`).
//!
//! ## Limits
//!
//! - Does not test a chain with more than three bindings.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

//! Schema index: declares the test leaves under `Chain/`; each leaf owns one
//! test.
#[path = "Chain/ChainInline.rs"]
pub mod ChainInline;

#[path = "Chain/ChainOfThreeInlined.rs"]
pub mod ChainOfThreeInlined;
