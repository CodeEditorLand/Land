//! # Lexical::Pipeline::Compile::Body: Body

use proc_macro2::{Group as Pm_Group, TokenStream as Stream, TokenTree};

use crate::Declare::Block::Struct as Block;
use crate::Declare::Block::Fn::Fn as Parse_Block;
use crate::Lexeme::Piece as Piece;

/// Parse one block body without a wrapping file (for tests and tooling).
pub fn Fn(Pieces:&[Piece::Enum]) -> Result<Block, String> {
	Parse_Block(Pieces)
}
