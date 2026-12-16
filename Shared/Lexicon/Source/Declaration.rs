//! # Declaration: one parsed lexicon item
//!
//! ## What this is
//!
//! The syntax of one `atom` or `shape` declaration: its kind, its name, its
//! parameters and its body (a `quote { ... }` template or a `|>` / `Then` pipe
//! of steps). `Step`, `Body` and `Declaration` are one parsed unit; the
//! `Parse` implementation owns every refusal of the definition grammar.
//!
//! ## Why it exists
//!
//! The definition language is parsed once, over token trees, before any shape
//! is folded. Keeping the grammar in one type means every refusal carries the
//! span of the token that broke it, and the compiler never re-parses text.
//!
//! ## What it refuses
//!
//! - A kind that is neither `atom` nor `shape`.
//! - A body that is not `quote { ... }` or a pipe of atoms and shapes.
//! - A missing `=` or trailing `;`.

use proc_macro2::TokenStream as Stream;
use syn::{
	Expr,
	Ident as SynIdent,
	Token,
	parse::{Parse, ParseStream},
};

/// One step of a pipe: `Atom`, `Atom(Arg, ...)`, or the same for a shape.
pub(crate) struct Step {
	pub(crate) Name:SynIdent,

	pub(crate) Argument:Vec<Expr>,
}

/// The body of an item: a template, or a pipe of atoms and shapes.
pub(crate) enum Body {
	Template(Stream),

	Pipe(Vec<Step>),
}

/// One item: an atom (not callable, composed) or a shape (callable).
pub(crate) struct Declaration {
	pub(crate) Is_Atom:bool,

	pub(crate) Name:SynIdent,

	pub(crate) Parameter:Vec<SynIdent>,

	pub(crate) Body:Body,
}

impl Parse for Declaration {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Kind:SynIdent = Input.parse()?;

		let Is_Atom = match Kind.to_string().as_str() {
			"atom" => true,

			"shape" => false,

			_ => {
				return Err(syn::Error::new(
					Kind.span(),
					"expected `atom` or `shape`",
				));
			},
		};

		let Name:SynIdent = Input.parse()?;

		let mut Parameter:Vec<SynIdent> = Vec::new();

		if Input.peek(syn::token::Paren) {
			let Parameter_Stream;

			syn::parenthesized!(Parameter_Stream in Input);

			while !Parameter_Stream.is_empty() {
				Parameter.push(Parameter_Stream.parse()?);

				if Parameter_Stream.is_empty() {
					break;
				}

				Parameter_Stream.parse::<Token![,]>()?;
			}
		}

		Input.parse::<Token![=]>()?;

		let Body = if Input.peek(SynIdent) && Input.peek2(syn::token::Brace) {
			let Quote:SynIdent = Input.parse()?;

			if Quote != "quote" {
				return Err(syn::Error::new(
					Quote.span(),
					"expected `quote { ... }` or a pipe of atoms and shapes",
				));
			}

			let Brace;

			syn::braced!(Brace in Input);

			let Template:Stream = Brace.parse()?;

			Body::Template(Template)
		} else {
			let mut Step_List:Vec<Step> = Vec::new();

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

				Step_List.push(Step { Name, Argument });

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

			Body::Pipe(Step_List)
		};

		Input.parse::<Token![;]>()?;

		Ok(Self { Is_Atom, Name, Parameter, Body })
	}
}
