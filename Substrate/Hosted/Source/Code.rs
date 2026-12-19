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
//! - `Env_Key`/`Env_Keys` MUST recognise namespace keys and collect literal env
//!   reads (`option_env!`, `env!`, `env::var`, `process.env[...]`,
//!   `process.env.X`).
//! - `Const` returns `None` for a file that does not parse or a const that is
//!   absent or not a string literal.

use std::collections::BTreeSet;

use proc_macro2::{Ident as IdentToken, Span, TokenStream};

/// Renders a token stream under a header comment.
pub fn Render(Tokens:TokenStream, Header:&str) -> String {
	format!("{}\n{}\n", Header, Tokens)
}

/// Renders a token stream under a header comment, formatted with
/// `prettyplease` after parsing with `syn`; falls back to `Render` when the
/// tokens are not a complete Rust file.
pub fn Pretty(Tokens:TokenStream, Header:&str) -> String {
	match syn::parse2::<syn::File>(Tokens.clone()) {
		Ok(File) => format!("{}\n{}", Header, prettyplease::unparse(&File)),

		Err(_) => Render(Tokens, Header),
	}
}

/// Creates a call-site identifier.
pub fn Ident(Name:&str) -> IdentToken {
	IdentToken::new(Name, Span::call_site())
}

/// Whether a key is in one of the named env namespaces: a prefix followed by
/// an uppercase letter or digit, with only alphanumerics/underscore after it.
pub fn Env_Key(Key:&str, Prefixes:&[&str]) -> bool {
	for Prefix in Prefixes {
		if let Some(Tail) = Key.strip_prefix(Prefix) {
			let mut Chars = Tail.chars();

			return match Chars.next() {
				Some(First) => {
					(First.is_ascii_uppercase() || First.is_ascii_digit())
						&& Chars.all(|Each| {
							Each.is_ascii_alphanumeric() || Each == '_'
						})
				},

				None => false,
			};
		}
	}

	false
}

/// Collect the literal env keys one text reads in the named namespaces:
/// `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]` and
/// `process.env.X`.
pub fn Env_Keys(Text:&str, Prefixes:&[&str], Into:&mut BTreeSet<String>) {
	for Marker in ["option_env!(\"", "env!(\"", "env::var(\"", "process.env[\""]
	{
		let mut Rest = Text;

		while let Some(At) = Rest.find(Marker) {
			Rest = &Rest[At + Marker.len()..];

			if let Some(End) = Rest.find('"') {
				let Key = &Rest[..End];

				if Env_Key(Key, Prefixes) {
					Into.insert(Key.to_string());
				}
			}
		}
	}

	let Marker = "process.env.";

	let mut Rest = Text;

	while let Some(At) = Rest.find(Marker) {
		Rest = &Rest[At + Marker.len()..];

		let Key:String = Rest
			.chars()
			.take_while(|Each| Each.is_ascii_alphanumeric() || *Each == '_')
			.collect();

		if Env_Key(&Key, Prefixes) {
			Into.insert(Key);
		}
	}
}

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
