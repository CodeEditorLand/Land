//! # Hosted::Platform::Is_Windows: compile-time Windows predicate
//!
//! ## Contract
//!
//! - `Const: bool` MUST be `true` exactly when the compile target is Windows.
//!
//! ## Limits
//!
//! - Compile-time only; branches on it fold away on other targets.

/// Whether the compile target is Windows.
pub const Const: bool = cfg!(windows);
