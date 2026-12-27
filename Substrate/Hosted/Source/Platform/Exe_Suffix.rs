//! # Hosted::Platform::Exe_Suffix: executable filename suffix
//!
//! ## Contract
//!
//! - `Const: &str` MUST be `.exe` on Windows and the empty string elsewhere.
//!
//! ## Limits
//!
//! - Suffix only; callers keep their own executable stem.

/// The executable filename suffix for the compile target.
#[cfg(windows)]
pub const Const: &str = ".exe";

/// The executable filename suffix for the compile target.
#[cfg(not(windows))]
pub const Const: &str = "";

const _: () = assert!(Const.len() == if cfg!(windows) { 4 } else { 0 });
