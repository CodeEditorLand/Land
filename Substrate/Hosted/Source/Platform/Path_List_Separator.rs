//! # Hosted::Platform::Path_List_Separator: `PATH`-style list separator
//!
//! ## Contract
//!
//! - `Const: char` MUST be `;` on Windows and `:` on every other target.
//!
//! ## Limits
//!
//! - For `PATH`/`Open`/extension-path lists; not a filesystem path separator.

/// The platform list separator used by `PATH`-style variables.
#[cfg(windows)]
pub const Const: char = ';';

/// The platform list separator used by `PATH`-style variables.
#[cfg(not(windows))]
pub const Const: char = ':';

const _: () = assert!(Const == if cfg!(windows) { ';' } else { ':' });
