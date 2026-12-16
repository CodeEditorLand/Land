//! # Lexicon::Compile: read `L!` blocks from Rust source
//!
//! ## What this is
//!
//! Lexes a Rust source string with `proc_macro2::TokenStream::from_str`, finds
//! every `L!` macro call and turns its token tree into a compiled `Table`.
//!
//! ## Why it exists
//!
//! The lexicon declarations live in ordinary Rust files (`L! { ... }`). One
//! token-stream reader serves the shared definition and each crate's local
//! lexemes without a parser or lossless syntax tree.
//!
//! ## What it refuses
//!
//! - Source that cannot be lexed as Rust tokens: returned with the lexer's
//!   message.
//! - No `L!` block: named as a refusal.
//! - A block that fails the definition grammar or the fold.

use proc_macro2::{
	Group as Pm_Group, TokenStream as Stream, TokenTree,
};

use crate::{
	Block::{Block, Fn as Parse_Block},
	Piece,
	Table::{From_Block, Table},
};

/// Every `L!` block in one source file, compiled in source order.
pub fn All(Source:&str) -> Result<Vec<Table>, String> {
	let Stream = Source
		.parse::<Stream>()
		.map_err(|Why| format!("lex error: {Why}"))?;

	let mut Groups:Vec<Pm_Group> = Vec::new();

	Collect(&Stream, &mut Groups);

	let mut Output = Vec::new();

	for Group in Groups {
		let Compiled = Piece::From_Group(&Group);

		let Block = Parse_Block(&Compiled.Pieces)?;

		Output.push(From_Block(Block)?);
	}

	Ok(Output)
}

/// The first `L!` block in one source file.
pub fn Fn(Source:&str) -> Result<Table, String> {
	let mut All = All(Source)?;

	match All.is_empty() {
		true => Err(String::from("no `L! { ... }` block found")),

		false => Ok(All.remove(0)),
	}
}

/// Parse one block body without a wrapping file (for tests and tooling).
pub fn Body(Pieces:&[Piece::Piece]) -> Result<Block, String> {
	Parse_Block(Pieces)
}

/// Collect every `L ! { ... }` group in a token stream, including nested
/// groups.
fn Collect(Stream:&Stream, Output:&mut Vec<Pm_Group>) {
	let Tokens:Vec<TokenTree> = Stream.clone().into_iter().collect();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		let Is_L = matches!(&Tokens[Index], TokenTree::Ident(Each) if Each == "L");

		if Is_L && Index + 2 < Tokens.len() {
			let Bang = matches!(&Tokens[Index + 1], TokenTree::Punct(Each) if Each.as_char() == '!');

			if Bang {
				if let TokenTree::Group(Group) = &Tokens[Index + 2] {
					Output.push(Group.clone());

					Index += 3;

					continue;
				}
			}
		}

		if let TokenTree::Group(Group) = &Tokens[Index] {
			Collect(&Group.stream(), Output);
		}

		Index += 1;
	}
}
