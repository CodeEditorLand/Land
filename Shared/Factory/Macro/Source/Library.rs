//! # FactoryMacro: the in-memory proc-macro face of Factory
//!
//! ## What this is
//!
//! `T!` as a Rust proc macro: it reads the call's token stream, expands it
//! with the `Lexicon` engine against the shared lexicon, and returns the
//! ordinary Rust tokens with their call-site spans preserved. `L!` compiles
//! a local `L! { local V ... }` block into a `macro_rules! V` whose arms are
//! the folded templates, so authored files can use local lexemes in memory
//! too.
//!
//! ## Why it exists
//!
//! rust-analyzer expands proc macros and `macro_rules!` in memory, so a file
//! that uses `T!`, local lexemes and pipes and is compiled by Cargo gets normal
//! Rust syntax highlighting, hover, go-to-definition and clicking. The
//! `Factory` library still provides the optional build-time generator for
//! on-disk ordinary Rust when wanted.
//!
//! ## What it refuses
//!
//! - An unknown shape or atom, wrong arity or malformed pipe: `compile_error!`
//!   with the lexicon's message.
//! - A `L!` block that is not the local form: `compile_error!`.
//! - A token that cannot be rebuilt as Rust: `compile_error!`.

#![allow(non_snake_case, non_upper_case_globals)]

use proc_macro::TokenStream;
use proc_macro2::{
	Delimiter as Pm_Delimiter, Group as Pm_Group, Ident as Pm_Ident,
	Literal as Pm_Literal, Punct as Pm_Punct, Spacing as Pm_Spacing,
	TokenStream as Stream, TokenTree as Pm_Tree,
};
use quote::quote;

use Lexicon::Piece::{Delimiter, Group, Leaf, Piece};

/// Expand one `T!` lexeme call into ordinary Rust tokens.
#[proc_macro]
pub fn T(Input:TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	let Pieces = To_Pieces(Stream);

	match Factory::Global::Compile().Expand(&Pieces) {
		Ok(Output) => To_Stream(&Output).into(),

		Err(Why) => {
			let Literal = Pm_Literal::string(&Why);

			quote! { compile_error!(#Literal) }.into()
		},
	}
}

/// Compile one local `L! { local V ... }` block into a `macro_rules! V`.
#[proc_macro]
pub fn L(Input:TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	let Pieces = To_Pieces(Stream);

	match Local_Macro(&Pieces) {
		Ok(Output) => Output.into(),

		Err(Why) => {
			let Literal = Pm_Literal::string(&Why);

			quote! { compile_error!(#Literal) }.into()
		},
	}
}

/// Compile a local block into a `macro_rules!` with one arm per shape.
fn Local_Macro(Pieces:&[Piece]) -> Result<Stream, String> {
	let Block = Lexicon::Block::Fn(Pieces)?;

	if !Block.Local {
		return Err(String::from(
			"FactoryMacro::L! accepts only `L! { local ... }`; the shared lexicon lives in Factory::Definition",
		));
	}

	let Table = Lexicon::Table::From_Block(Block)?;

	let Macro_Name =
		Pm_Ident::new(Table.Name.as_deref().unwrap_or("T"), proc_macro2::Span::call_site());

	let Dollar = Pm_Punct::new('$', Pm_Spacing::Alone);

	let mut Arms:Vec<Stream> = Vec::new();

	for Shape in &Table.Shape {
		let Name = Pm_Ident::new(&Shape.Name, proc_macro2::Span::call_site());

		let Parameters:Vec<Stream> = Shape
			.Parameter
			.iter()
			.map(|Each| {
				let Param = Pm_Ident::new(Each, proc_macro2::Span::call_site());

				quote! { #Dollar #Param : expr }
			})
			.collect();

		let Body = Dollarize(&Shape.Template)?;

		Arms.push(quote! {
			( #Name ( #(#Parameters),* ) ) => { #Body };
		});
	}

	Ok(quote! {
		#[allow(unused_macros)]
		macro_rules! #Macro_Name {
			#(#Arms)*
		}
	})
}

/// Turn `#Param` holes in a folded template into `$Param` macro metavariables.
fn Dollarize(Pieces:&[Piece]) -> Result<Stream, String> {
	let mut Output = Stream::new();

	let mut Index = 0usize;

	while Index < Pieces.len() {
		if let Piece::Leaf(One) = &Pieces[Index] {
			if One.Text == "#" {
				if let Some(Piece::Leaf(Next)) = Pieces.get(Index + 1) {
					if Next.Is_Ident() {
						let Dollar = Pm_Punct::new('$', Pm_Spacing::Alone);

						Output.extend(Some(Pm_Tree::Punct(Dollar)));

						Output.extend(Some(Pm_Tree::Ident(Pm_Ident::new(
							&Next.Text,
							Next.Span,
						))));

						Index += 2;

						continue;
					}
				}
			}
		}

		match &Pieces[Index] {
			Piece::Group(Group) => {
				let Delimiter = match Group.Delimiter {
					Delimiter::Parenthesis => Pm_Delimiter::Parenthesis,

					Delimiter::Brace => Pm_Delimiter::Brace,

					Delimiter::Bracket => Pm_Delimiter::Bracket,
				};

				let Inner = Dollarize(&Group.Pieces)?;

				Output.extend(Some(Pm_Tree::Group(Pm_Group::new(
					Delimiter, Inner,
				))));
			},

			Piece::Leaf(One) => {
				if One.Trivia() {
					Index += 1;

					continue;
				}

				Output.extend(To_Stream(std::slice::from_ref(&Pieces[Index])));
			},
		}

		Index += 1;
	}

	Ok(Output)
}

/// Convert a proc-macro token stream into Lexicon pieces, keeping spans.
fn To_Pieces(Stream:Stream) -> Vec<Piece> {
	let mut Output = Vec::new();

	for Token in Stream {
		match Token {
			Pm_Tree::Group(Group_Token) => {
				let Delimiter = match Group_Token.delimiter() {
					Pm_Delimiter::Parenthesis => Delimiter::Parenthesis,

					Pm_Delimiter::Brace => Delimiter::Brace,

					Pm_Delimiter::Bracket => Delimiter::Bracket,

					Pm_Delimiter::None => Delimiter::Parenthesis,
				};

				Output.push(Piece::Group(Group {
					Delimiter,

					Pieces:To_Pieces(Group_Token.stream()),
				}));
			},

			Pm_Tree::Ident(Ident) => {
				Output.push(Piece::Leaf(Leaf::Token_Ident(
					Ident.to_string(),

					Ident.span(),
				)));
			},

			Pm_Tree::Punct(Punct) => {
				Output.push(Piece::Leaf(Leaf::Token_Punct(
					Punct.as_char().to_string(),

					Punct.span(),

					Punct.spacing() == Pm_Spacing::Joint,
				)));
			},

			Pm_Tree::Literal(Literal) => {
				Output.push(Piece::Leaf(Leaf::Token_Literal(
					Literal.to_string(),

					Literal.span(),
				)));
			},
		}
	}

	Output
}

/// Convert expanded pieces back to a proc-macro token stream.
fn To_Stream(Pieces:&[Piece]) -> Stream {
	let mut Output = Stream::new();

	for (Index, Each) in Pieces.iter().enumerate() {
		match Each {
			Piece::Group(Group) => {
				let Inner = To_Stream(&Group.Pieces);

				let Delimiter = match Group.Delimiter {
					Delimiter::Parenthesis => Pm_Delimiter::Parenthesis,

					Delimiter::Brace => Pm_Delimiter::Brace,

					Delimiter::Bracket => Pm_Delimiter::Bracket,
				};

				Output.extend(Some(Pm_Tree::Group(Pm_Group::new(
					Delimiter, Inner,
				))));
			},

			Piece::Leaf(Leaf) => {
				if Leaf.Trivia() {
					continue;
				}

				if Leaf.Is_Ident() {
					Output.extend(Some(Pm_Tree::Ident(Pm_Ident::new(
						&Leaf.Text,

						Leaf.Span,
					))));

					continue;
				}

				if Leaf.Is_Literal() {
					match Leaf.Text.parse::<Pm_Literal>() {
						Ok(mut Literal) => {
							Literal.set_span(Leaf.Span);

							Output.extend(Some(Pm_Tree::Literal(Literal)));
						},

						Err(_) => {
							Output.extend(Some(Pm_Tree::Ident(Pm_Ident::new(
								&Leaf.Text,

								Leaf.Span,
							))));
						},
					}

					continue;
				}

				let Chars:Vec<char> = Leaf.Text.chars().collect();

				for (At, Char) in Chars.iter().enumerate() {
					let Next_Punct = match Chars.len() > 1 && At + 1 < Chars.len() {
						true => true,

						false => Next_Is_Punct(Pieces, Index + 1),
					};

					let Spacing = match Next_Punct || Leaf.Joint {
						true => Pm_Spacing::Joint,

						false => Pm_Spacing::Alone,
					};

					let mut Punct = Pm_Punct::new(*Char, Spacing);

					Punct.set_span(Leaf.Span);

					Output.extend(Some(Pm_Tree::Punct(Punct)));
				}
			},
		}
	}

	Output
}

/// Whether the next non-trivia piece is punctuation.
fn Next_Is_Punct(Pieces:&[Piece], Start:usize) -> bool {
	let mut Index = Start;

	while Index < Pieces.len() {
		match &Pieces[Index] {
			Piece::Leaf(Leaf) if Leaf.Trivia() => {
				Index += 1;
			},

			Piece::Leaf(Leaf) => {
				return !Leaf.Is_Ident() && !Leaf.Is_Literal();
			},

			Piece::Group(_) => return false,
		}
	}

	false
}
