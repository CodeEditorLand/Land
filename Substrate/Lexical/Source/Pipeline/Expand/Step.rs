//! # Lexical::Pipeline::Expand::Step: Step

use proc_macro2::Span;

use crate::Lexeme::Piece::Enum as Piece;

/// One parsed pipe step.
pub(in crate::Pipeline::Expand) struct Struct {
	pub(in crate::Pipeline::Expand) Name:String,

	pub(in crate::Pipeline::Expand) Span:Span,

	pub(in crate::Pipeline::Expand) Argument:Vec<Vec<Piece>>,
}
