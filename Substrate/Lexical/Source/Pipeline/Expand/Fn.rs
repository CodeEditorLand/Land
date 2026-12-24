//! # Lexical::Pipeline::Expand::Fn: Fn

use proc_macro2::Span;

use crate::Pipeline::Expand::Call_Form::Fn as Call_Form;
use crate::Pipeline::Expand::Call::Fn as Call;
use crate::Pipeline::Expand::Split_Pipe::Fn as Split_Pipe;
use crate::Pipeline::Expand::Pipe::Fn as Pipe;
use crate::Lexeme::Piece::Text::Normalize::Fn as Normalize;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Pipeline::Table::Struct as Table;

/// Expand one call or pipe against the table.
pub fn Fn(Table:&Table, Input:&[Piece]) -> Result<Vec<Piece>, String> {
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
