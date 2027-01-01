//! # Spatial::Path::Strip_Suffix: remove one trailing suffix
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Suffix>) -> &str` MUST remove one trailing `Suffix` when
//!   present.
//!
//! ## Limits
//!
//! - Removes one suffix only; otherwise returns the input.

/// Removes one trailing `Suffix` when present.
pub fn Fn<'a>(Text: &'a str, Suffix: &str) -> &'a str {
	Text.strip_suffix(Suffix).unwrap_or(Text)
}
