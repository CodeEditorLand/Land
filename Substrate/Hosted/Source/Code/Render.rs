//! # Hosted::Code::Render: a token stream under a header comment
//!
//! ## Contract
//!
//! - `Fn(<Tokens>, <Header>) -> String`: renders `<Header>`, a newline,
//!   `<Tokens>`, and a trailing newline; an empty header renders the tokens
//!   with one trailing newline.
//! - `MUST` emit one trailing newline in both cases (mechanism: `format!`).
//!
//! ## Limits
//!
//! - Does not format the tokens; `Pretty::Fn` parses and formats.

/// Renders a token stream under a header comment.
pub fn Fn(Tokens: TokenStream, Header: &str) -> String {
	match Header.is_empty() {
		true => format!("{Tokens}\n"),

		false => format!("{}\n{}\n", Header, Tokens),
	}
}

use proc_macro2::TokenStream;
