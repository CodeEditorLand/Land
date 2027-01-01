//! # Spatial::Path::Slash: normalise path separators
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String` MUST turn `\` into `/`.
//!
//! ## Limits
//!
//! - Replaces backslashes only.

/// Normalises path separators to `/`.
pub fn Fn(Text: &str) -> String { Text.replace('\\', "/") }
