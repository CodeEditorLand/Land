//! # Projective::File::Digest_Of: the SHA-256 of a whole text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String` MUST delegate to
//!   `Compositional::Graph::Fold::Digest_Of::Fn`.
//!
//! ## Limits
//!
//! - Text input only.

/// The SHA-256 of a whole text, as hex.
pub fn Fn(Text: &str) -> String {
	Compositional::Graph::Fold::Digest_Of::Fn(Text)
}
