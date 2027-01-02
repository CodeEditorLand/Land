//! # LibraryStore::Build::Emit::Render_Text: render Rust source text as formatted Rust; the caller stamps provenance on emit

/// Render Rust source text as formatted Rust; the caller stamps provenance on
/// emit.
pub fn Fn(Text: &str) -> Result<String, String> {
	let File = syn::parse_file(Text).map_err(|Each| {
		format!("generated text does not parse as Rust: {Each}")
	})?;

	Ok(Hosted::Code::Pretty::Fn(quote! { #File }, ""))
}

use super::*;
