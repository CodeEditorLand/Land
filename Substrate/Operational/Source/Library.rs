//! # Operational: the invocation context and operation substrate
//!
//! ## Contract
//!
//! - `Context`, `Activation`, `Reduce`, `Seal` and `Migration` MUST own the
//!   invocation context, activation vocabulary, pure in-memory reducers, pure
//!   sealing helpers and the safe-schema-change allow-list.
//! - No store or Element dependency; only std, `Kernel`, `Evidential` and
//!   `Compositional`.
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

pub use Kernel::Identity::{Digest, Digest_Of};

pub mod Context;

pub mod Activation;

pub mod Reduce;

pub mod Seal;

pub mod Migration;
