//! # Lexical::Pipeline::Compile::Body: Body

/// Parse one block body without a wrapping file (for tests and tooling).
pub fn Fn(Pieces: &[Piece::LexemePiece]) -> Result<Block, String> {
	Parse_Block(Pieces)
}

use proc_macro2::{Group as Pm_Group, TokenStream as Stream, TokenTree};

use crate::{
	Declare::Block::{DeclareBlock as Block, Fn::Fn as Parse_Block},
	Lexeme::Piece,
};
