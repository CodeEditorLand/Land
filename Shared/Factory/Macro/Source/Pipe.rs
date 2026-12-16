//! # Pipe: the steps after the first `|>` or `Then`
//!
//! ## What this is
//!
//! The call-site pipe grammar: a sequence of `Atom`, `Atom(Arg, ...)` or
//! shape steps separated by `|>` or `Then` (the two spellings are the same
//! adjacency relation and may be mixed).
//!
//! ## Why it exists
//!
//! A pipe names granular atoms directly without declaring a shape. Parsing it
//! as a list of steps lets one loop apply each step to the accumulated
//! expression, with the same atom-first, shape-second resolution the folder
//! uses.
//!
//! ## What it refuses
//!
//! - Trailing tokens after the last step.
//! - A step that is not an identifier, with an optional argument list.

use syn::{
	Expr,
	Ident as SynIdent,
	Token,
	parse::{Parse, ParseStream},
};

/// One step of a call-site pipe: `Atom`, `Atom(Arg, ...)`.
pub(crate) struct Step {
	pub(crate) Name:SynIdent,

	pub(crate) Argument:Vec<Expr>,
}

/// The steps after the first `|>`.
pub(crate) struct Pipe(pub(crate) Vec<Step>);

impl Parse for Pipe {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let mut Output:Vec<Step> = Vec::new();

		loop {
			let Name:SynIdent = Input.parse()?;

			let mut Argument:Vec<Expr> = Vec::new();

			if Input.peek(syn::token::Paren) {
				let Content;

				syn::parenthesized!(Content in Input);

				while !Content.is_empty() {
					Argument.push(Content.parse()?);

					if Content.is_empty() {
						break;
					}

					Content.parse::<Token![,]>()?;
				}
			}

			Output.push(Step { Name, Argument });

			let Next_Then = if Input.peek(SynIdent) {
				let Fork = Input.fork();

				let Word:SynIdent = Fork.parse()?;

				Word == "Then"
			} else {
				false
			};

			if Input.peek(Token![|]) {
				Input.parse::<Token![|]>()?;

				Input.parse::<Token![>]>()?;
			} else if Next_Then {
				let _:SynIdent = Input.parse()?;
			} else {
				break;
			}
		}

		if !Input.is_empty() {
			return Err(Input.error("trailing tokens after the pipe"));
		}

		Ok(Self(Output))
	}
}
