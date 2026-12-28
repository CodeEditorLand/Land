//! # Spatial::Path::Module: normalise a module or entry identity
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String` MUST turn `\` into `/` and drop leading `./`
//!   segments.
//!
//! ## Limits
//!
//! - Replaces separators and leading `./` only; does not resolve `..`.

/// Normalises a module or entry identity to forward slashes without a leading
/// `./`.
pub fn Fn(Text:&str) -> String {

	Text.replace('\\', "/").trim_start_matches("./").to_string()
}
