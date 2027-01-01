//! # Factory::Report::DigestOf: digest of report text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: SHA-256 of UTF-8 text as lowercase hex, delegated
//!   to the Connective seal.
//!
//! ## Limits
//!
//! - Hashes the text as given; no canonicalisation.

/// SHA-256 of UTF-8 text as lowercase hex, delegated to the Connective seal.
pub fn Fn(Text: &str) -> String {
	Compositional::Graph::Fold::Digest_Of::Fn(Text)
}
