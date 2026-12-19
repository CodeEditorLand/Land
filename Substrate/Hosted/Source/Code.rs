//! # Hosted::Code: Rust source rendering and const reading (quote + syn)
//!
//! ## What this is
//!
//! One owner for Rust code generation helpers: `Render` wraps a `quote` token
//! stream with a file header, `Ident` makes a call-site ident, and `Const`
//! reads a string const out of Rust source with `syn::parse_file`. Callers
//! emit through this module, never by building Rust source with `format!`.
//!
//! ## What it refuses
//!
//! - `Const` returns `None` for a file that does not parse or a const that is
//!   absent or not a string literal.

use proc_macro2::{Ident as IdentToken, Span, TokenStream};

/// Renders a token stream under a header comment.
pub fn Render(Tokens:TokenStream, Header:&str) -> String {
	format!("{}\n{}\n", Header, Tokens)
}

/// Creates a call-site identifier.
pub fn Ident(Name:&str) -> IdentToken { IdentToken::new(Name, Span::call_site()) }

/// Reads the string literal value of const `Name` from Rust source text.
pub fn Const(Text:&str, Name:&str) -> Option<String> {
	let File = syn::parse_file(Text).ok()?;

	for Item in File.items {
		if let syn::Item::Const(Const) = Item {
			if Const.ident == Name {
				if let syn::Expr::Lit(syn::ExprLit {
					lit: syn::Lit::Str(Value),
					..
				}) = *Const.expr
				{
					return Some(Value.value());
				}
			}
		}
	}

	None
}
