//! # LibraryStore::Build::Emit::Render: render tokens as formatted Rust; the caller stamps provenance on emit
//!
//! ## Contract
//!
//! - `Fn(Tokens) -> Result<String, String>`: formats tokens through
//!   `Render_Header::Fn` with no banner, which uses the strict
//!   `Hosted::Code::Try_Pretty::Fn`; a parse failure is returned as `Err`.
//! - Generated files MUST arrive as `quote!`/`syn` tokens; no string
//!   concatenation is rendered here.
//!
//! ## Limits
//!
//! - Formatting only; the caller owns the token model and provenance stamp.

/// Render tokens as formatted Rust; the caller stamps provenance on emit.
pub fn Fn(Tokens: TokenStream) -> Result<String, String> {
	Render_Header::Fn(Tokens, "")
}

use super::*;
