//! # Hosted::Code::Const: the string literal of a top-level const
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Name>) -> Option<String>`: the string literal of a top-level
//!   `const <Name>` parsed with `syn::parse_file`; `None` when the file does
//!   not parse, the const is absent, or its value is not a string literal
//!   (mechanism: `Option`).
//! - `MUST` read top-level items only (mechanism: `File.items`).
//!
//! ## Limits
//!
//! - Nested modules and `static` are not searched.
//! - Returns the first matching top-level const.

/// Reads the string literal value of const `Name` from Rust source text.
pub fn Fn(Text: &str, Name: &str) -> Option<String> {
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
