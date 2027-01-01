//! # Hosted::Platform::Is_MacOS: compile-time macOS predicate
//!
//! ## Contract
//!
//! - `Const: bool` MUST be `true` exactly when the compile target is macOS.
//!
//! ## Limits
//!
//! - Compile-time only; branches on it fold away on other targets.

/// Whether the compile target is macOS.
pub const Const: bool = cfg!(target_os = "macos");
