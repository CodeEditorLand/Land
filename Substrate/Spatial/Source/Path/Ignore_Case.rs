//! # Spatial::Path::Ignore_Case: compile-time path case policy
//!
//! ## Contract
//!
//! - `Const: bool` MUST be `false` on Linux and `true` on every other target:
//!   local file paths compare ASCII-case-insensitively on Windows and macOS and
//!   case-sensitively on Linux.
//!
//! ## Limits
//!
//! - One compile-time policy for local paths; non-`file` URI schemes always
//!   ignore case and keep that rule at the URI owner. ASCII folding only.

/// Whether local filesystem path comparisons fold ASCII case on this target.
#[cfg(target_os = "linux")]
pub const Const: bool = false;

/// Whether local filesystem path comparisons fold ASCII case on this target.
#[cfg(not(target_os = "linux"))]
pub const Const: bool = true;

const _: () = assert!(Const == !cfg!(target_os = "linux"));
