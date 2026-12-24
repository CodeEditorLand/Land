//! # LibraryStore::Build::Emit::Render_Header

/// Render tokens as formatted Rust under an explicit documented header.
pub fn Fn(
	Tokens:TokenStream,

	Banner:&str,
) -> Result<String, String> {
	syn::parse2::<syn::File>(Tokens.clone()).map_err(|Each| {
		format!("generated tokens do not parse as Rust: {Each}")
	})?;

	Ok(Hosted::Code::Pretty::Fn(Tokens, Banner))
}

use super::*;
