//! # Hosted::MIME::FromExtension::Bare: parameter-free media type by extension
//!
//! ## Contract
//!
//! - `Fn(<Extension>) -> Option<&'static str>`: looks up one extension exactly
//!   like `super::Fn` (optional leading `.`, ASCII case-insensitive) and
//!   returns the media type with any `; parameter` suffix removed. Unknown or
//!   empty extensions return `None`.
//!
//! ## Limits
//!
//! - The spelling comes from the one canonical table; this module adds no rows.
//!   Source-language classification that differs from the HTTP type stays with
//!   the indexing owner as an explicit override.

/// Parameter-free media type for one extension, or `None` when unknown.
pub fn Fn(Extension:&str) -> Option<&'static str> {

	super::Fn(Extension).map(crate::MIME::Bare::Fn)
}
