//! # Build::Render: render generated tokens as formatted Rust

/// Render tokens as formatted Rust: the body of a generated file, parsed as a
/// `syn::File` and printed by `prettyplease`. A token stream that does not
/// parse is refused with the parser's message.
pub fn Fn(Tokens: proc_macro2::TokenStream) -> Result<String, String> {
	let File = syn::parse2::<syn::File>(Tokens).map_err(|Each| {
		format!("generated tokens do not parse as Rust: {Each}")
	})?;

	Ok(prettyplease::unparse(&File))
}
