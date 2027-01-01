//! # Lexical::Pipeline::Expand::Fn: Fn

/// Expand one call or pipe against the table.
pub fn Fn(Table: &Table, Input: &[Piece]) -> Result<Vec<Piece>, String> {
	let Input = Normalize(Input);

	if let Some((Name, Span, Argument)) = Call_Form(&Input) {
		return Call(Table, &Name, Span, &Argument);
	}

	match Split_Pipe(&Input) {
		Some((Expr, Steps)) => Pipe(Table, Expr, Steps),

		None => {
			Err(String::from(
				"T! takes one shape call `Name(Arg, ...)` or a pipe `Expr |> \
				 Atom |> ...`",
			))
		},
	}
}

use proc_macro2::Span;

use crate::{
	Lexeme::Piece::{LexemePiece as Piece, Text::Normalize::Fn as Normalize},
	Pipeline::{
		Expand::{
			Call::Fn as Call,
			Call_Form::Fn as Call_Form,
			Pipe::Fn as Pipe,
			Split_Pipe::Fn as Split_Pipe,
		},
		Table::PipelineTable as Table,
	},
};
