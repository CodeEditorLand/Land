//! # Hosted::Platform::OS: compile-time target OS name
//!
//! ## Contract
//!
//! - `Const: &str` MUST be the compile target's OS name in Rust's spelling
//!   (`windows`, `macos`, `linux`, ...).
//!
//! ## Limits
//!
//! - Fixed at compile time; never probes the runtime host.

/// The compile target's OS name (`std::env::consts::OS`).
pub const Const: &str = std::env::consts::OS;
