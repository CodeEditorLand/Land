//! # Hosted::Platform::Is_Linux: compile-time Linux predicate
//!
//! ## Contract
//!
//! - `Const: bool` MUST be `true` exactly when the compile target is Linux.
//!
//! ## Limits
//!
//! - Compile-time only; branches on it fold away on other targets.

/// Whether the compile target is Linux.
pub const Const: bool = cfg!(target_os = "linux");
