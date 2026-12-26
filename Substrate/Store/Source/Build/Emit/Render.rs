//! # LibraryStore::Build::Emit::Render

/// Render tokens as formatted Rust; the caller stamps provenance on emit.
pub fn Fn(Tokens:TokenStream) -> Result<String, String> {

	Render_Header::Fn(Tokens, "")
}

use super::*;
