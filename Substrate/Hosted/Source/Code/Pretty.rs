//! # Hosted::Code::Pretty: formatted Rust source from tokens
//!
//! ## Contract
//!
//! - `Fn(<Tokens>, <Header>) -> String`: parses with `syn::parse2` and formats
//!   with `prettyplease`, falling back to `Render::Fn` when the tokens are not
//!   a complete Rust file (mechanism: `match` on the parse).
//! - `MUST` keep the header above the formatted file when non-empty (mechanism:
//!   `format!`).
//!
//! ## Limits
//!
//! - `prettyplease` output may reflow lines; callers that need a stable header
//!   position pass a header comment.
//! - Falls back to raw rendering on any parse error.

use proc_macro2::TokenStream;

/// Renders a token stream under a header comment, formatted with
/// `prettyplease` after parsing with `syn`; falls back to `Render` when the
/// tokens are not a complete Rust file.
pub fn Fn(Tokens:TokenStream, Header:&str) -> String {

	match syn::parse2::<syn::File>(Tokens.clone()) {
		Ok(File) => {
			match Header.is_empty() {
				true => prettyplease::unparse(&File),

				false => {
					format!("{}\n{}", Header, prettyplease::unparse(&File))
				},
			}
		},

		Err(_) => super::Render::Fn(Tokens, Header),
	}
}
