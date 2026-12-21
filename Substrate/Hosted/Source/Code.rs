//! # Hosted::Code: Rust source rendering and const reading (quote + syn)
//!
//! ## Contract
//!
//! - `Render(<Tokens>, <Header>) -> String`: renders `<Header>`, a newline,
//!   `<Tokens>`, and a trailing newline.
//! - `Pretty(<Tokens>, <Header>) -> String`: parses with `syn::parse2` and
//!   formats with `prettyplease`, falling back to `Render` when the tokens are
//!   not a complete Rust file (mechanism: `match` on the parse).
//! - `Ident(<Name>) -> IdentToken`: a call-site identifier.
//! - `Env_Key(<Key>, <Prefixes>) -> bool`: a prefix followed by an uppercase
//!   letter or digit, then only alphanumerics and `_`.
//! - `Env_Keys(<Text>, <Prefixes>, <Into>)`: inserts the literal keys read via
//!   `option_env!`, `env!`, `env::var`, `process.env[...]` and `process.env.X`
//!   in the named namespaces.
//! - `Const(<Text>, <Name>) -> Option<String>`: the string literal of a
//!   top-level `const <Name>` parsed with `syn::parse_file`; `None` when the
//!   file does not parse, the const is absent, or its value is not a string
//!   literal (mechanism: `Option`).
//! - `Parse(<Path>) -> Result<syn::File, Vec<String>>`: reads one Rust file as
//!   UTF-8 and parses it with `syn::parse_file`, naming the path in every
//!   error.
//!
//! ## Limits
//!
//! - `Env_Keys` is textual (marker scan), not AST-based; computed keys and
//!   aliases are not seen.
//! - `Const` reads top-level items only; nested modules and `static` are not
//!   searched.
//! - Callers MUST emit through this module, never build Rust source with
//!   `format!`.

use bbtree::unsync::BBTreeSet;
use proc_macro2::{Ident as IdentToken, Span, TokenStream};

/// Renders a token stream under a header comment.
pub fn Render(Tokens:TokenStream, Header:&str) -> String {
	match Header.is_empty() {
		true => format!("{Tokens}\n"),

		false => format!("{}\n{}\n", Header, Tokens),
	}
}

/// Renders a token stream under a header comment, formatted with
/// `prettyplease` after parsing with `syn`; falls back to `Render` when the
/// tokens are not a complete Rust file.
pub fn Pretty(Tokens:TokenStream, Header:&str) -> String {
	match syn::parse2::<syn::File>(Tokens.clone()) {
		Ok(File) => {
			match Header.is_empty() {
				true => prettyplease::unparse(&File),

				false => {
					format!("{}\n{}", Header, prettyplease::unparse(&File))
				},
			}
		},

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

			if let Some(First) = Chars.next() {
				if (First.is_ascii_uppercase() || First.is_ascii_digit())
					&& Chars
						.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
				{
					return true;
				}
			}
		}
	}

	false
}

/// Collect the literal env keys one text reads in the named namespaces:
/// `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]` and
/// `process.env.X`.
pub fn Env_Keys(Text:&str, Prefixes:&[&str], Into:&mut BBTreeSet<String>) {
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

/// Reads and parses one Rust file, naming the path in every error.
pub fn Parse(Path:&std::path::Path) -> Result<syn::File, Vec<String>> {
	let Text = match std::fs::read_to_string(Path) {
		Ok(Text) => Text,

		Err(Error) => {
			return Err(vec![format!("{}: {Error}", Path.display())]);
		},
	};

	match syn::parse_file(&Text) {
		Ok(File) => Ok(File),

		Err(Error) => Err(vec![format!("{}: {Error}", Path.display())]),
	}
}
