//! # Invocation: one shape call `Name(Arg, ...)`
//!
//! ## What this is
//!
//! The call language of `T!`: exactly one shape name followed by a
//! parenthesised list of Rust expressions. Trailing tokens are refused.
//!
//! ## Why it exists
//!
//! The call language is flat on purpose: a call is a name and arguments, no
//! nested shape calls and no operators. Parsing it with `syn::Expr` for each
//! argument means the macro never rewrites argument tokens and every span
//! stays the compiler's own.
//!
//! ## What it refuses
//!
//! - Trailing tokens after the closing parenthesis: refused with the shape
//!   syntax named.
//! - An argument that is not a Rust expression: `syn` reports its span.

use syn::{
	Expr,
	Ident as SynIdent,
	Token,
	parse::{Parse, ParseStream},
};

/// One shape call: `Name(Arg, ...)`.
pub(crate) struct Call {
	pub(crate) Name:SynIdent,

	pub(crate) Argument:Vec<Expr>,
}

impl Parse for Call {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Name:SynIdent = Input.parse()?;

		let Body;

		syn::parenthesized!(Body in Input);

		let mut Argument:Vec<Expr> = Vec::new();

		while !Body.is_empty() {
			Argument.push(Body.parse()?);

			if Body.is_empty() {
				break;
			}

			Body.parse::<Token![,]>()?;
		}

		if !Input.is_empty() {
			return Err(Input.error(
				"T! takes one shape call `Name(Arg, ...)` or a pipe `Expr |> \
				 Atom |> ...`",
			));
		}

		Ok(Self { Name, Argument })
	}
}
