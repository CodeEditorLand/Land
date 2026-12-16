//! # FactoryMacro: the in-memory proc-macro face of Factory
//!
//! ## What this is
//!
//! `T!` as a Rust proc macro: it reads the call's token stream, expands it
//! with the rowan-based `Lexicon` engine against the shared lexicon, and
//! returns the ordinary Rust tokens with their call-site spans preserved.
//!
//! ## Why it exists
//!
//! rust-analyzer expands proc macros in memory, so a file that uses `T!` and
//! is compiled by Cargo gets normal Rust syntax highlighting, hover,
//! go-to-definition and clicking. The `Factory` library still provides the
//! build-time generator for on-disk ordinary Rust when wanted.
//!
//! ## What it refuses
//!
//! - An unknown shape or atom, wrong arity or malformed pipe: `compile_error!`
//!   with the lexicon's message.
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
