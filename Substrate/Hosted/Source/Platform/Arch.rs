//! # Hosted::Platform::Arch: compile-time target architecture name
//!
//! ## Contract
//!
//! - `Const: &str` MUST be the compile target's architecture in Rust's
//!   spelling (`x86_64`, `aarch64`, `x86`, ...).
//!
//! ## Limits
//!
//! - Fixed at compile time; never probes the runtime host.

/// The compile target's architecture (`std::env::consts::ARCH`).
pub const Const: &str = std::env::consts::ARCH;
