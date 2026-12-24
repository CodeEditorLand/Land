//! # Lexical::Pipeline::Expand::Step: Step

use proc_macro2::Span;

use crate::Lexeme::Piece::Enum as Piece;

/// One parsed pipe step.
pub(in crate::Pipeline::Expand) struct Struct {
	Name:String,

	Span:Span,

	Argument:Vec<Vec<Piece>>,
}
