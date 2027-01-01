//! # Hosted::Code::Pretty: formatted Rust source from tokens
//!
//! ## Contract
//!
//! - `Fn(<Tokens>, <Header>) -> String`: parses through `Try_Pretty::Fn` and
//!   formats with `prettyplease`, falling back to `Render::Fn` when the tokens
//!   are not a complete Rust file (mechanism: `match` on the strict result).
//! - `Try_Pretty::Fn` owns the strict parse and format; this tolerant wrapper
//!   only adds the fallback.
//! - `MUST` keep the header above the formatted file when non-empty (mechanism:
//!   `format!`).
//!
//! ## Limits
//!
//! - `prettyplease` output may reflow lines; callers that need a stable header
//!   position pass a header comment.
//! - Falls back to raw rendering on any parse error.

/// Renders a token stream under a header comment, formatted with
/// `prettyplease` after parsing with `syn`; falls back to `Render` when the
/// tokens are not a complete Rust file.
pub fn Fn(Tokens: TokenStream, Header: &str) -> String {
	match super::Try_Pretty::Fn(Tokens.clone()) {
		Ok(Formatted) => {
			match Header.is_empty() {
				true => Formatted,

				false => format!("{}\n{}", Header, Formatted),
			}
		},

		Err(_) => super::Render::Fn(Tokens, Header),
	}
}

use proc_macro2::TokenStream;
