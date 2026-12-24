//! # Identity::Inventory::Slashed: one path as identity text
//!
//! ## Contract
//!
//! - `Fn(<At>) -> String`: one absolute path as identity text, `/` separators
//!   on every platform.
//!
//! ## Limits
//!
//! - Replaces `\\` with `/`; no canonicalisation.

/// One absolute path as identity text: `/` separators on every platform.
pub(super) fn Fn(At:&Path) -> String { At.to_string_lossy().replace('\\', "/") }

use std::path::Path;
