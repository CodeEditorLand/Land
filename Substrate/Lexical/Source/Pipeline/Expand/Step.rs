//! # Lexical::Pipeline::Expand::Step: Step

/// One parsed pipe step.
pub(in crate::Pipeline::Expand) struct ExpandStepRow {
	pub(in crate::Pipeline::Expand) Name: String,

	pub(in crate::Pipeline::Expand) Span: Span,

	pub(in crate::Pipeline::Expand) Argument: Vec<Vec<Piece>>,
}

use proc_macro2::Span;

use crate::Lexeme::Piece::LexemePiece as Piece;
