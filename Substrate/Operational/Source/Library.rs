//! # Operational: the invocation context and operation substrate
//!
//! ## Contract
//!
//! - `Context` MUST own the thread-local invocation context (`With`, `Current`,
//!   `For_Lifecycle`) and the deterministic `Random` generator.
//! - No store or Element dependency; only std.
//!
//! ## Limits
//!
//! - Descriptive context only; consumers enforce their own sender rules.
//! - No I/O and no persistence.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

pub mod Context;

pub mod Reduce;

pub mod Seal;
