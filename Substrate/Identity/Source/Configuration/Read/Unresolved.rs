//! # Identity::Configuration::Read::Unresolved: unobserved inputs
//!
//! ## Contract
//!
//! - `Const`: the inputs this reader cannot observe, named rather than
//!   omitted.
//!
//! ## Limits
//!
//! - A fixed list of five names.

/// The inputs this reader cannot observe, named rather than omitted.
pub(super) const Const:[&str; 5] =
	["linker", "lto", "codegen-units", "native-toolchain", "generated-sources"];
