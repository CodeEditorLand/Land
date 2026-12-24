//! # Lexical::Pipeline::Expand::Call: Call

use proc_macro2::Span;

use crate::Lexeme::Piece::Text::Normalize::Fn as Normalize;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Pipeline::Table::Struct as Table;
use crate::Declare::Folder::Substitute as Substitute;

/// Expand one named shape call.
pub(in crate::Pipeline::Expand) fn Fn(
	Table:&Table,

	Name:&str,

	Span:Span,

	Argument:&[Vec<Piece>],
) -> Result<Vec<Piece>, String> {
	let Some(Shape) = Table.Shape.iter().find(|Each| Each.Name == Name) else {
		let Known:Vec<String> = Table
			.Shape
			.iter()
			.map(|Each| format!("{} {}", Each.ID, Each.Name))
			.collect();

		return Err(format!(
			"unknown shape `{Name}`; known shapes: {}",
			Known.join(", ")
		));
	};

	if Argument.len() != Shape.Parameter.len() {
		return Err(format!(
			"shape `{Name}` expects {} arguments, got {}",
			Shape.Parameter.len(),
			Argument.len()
		));
	}

	let Pairs:Vec<(String, Vec<Piece>)> = Shape
		.Parameter
		.iter()
		.zip(Argument.iter())
		.map(|(Parameter, Value)| (Parameter.clone(), Normalize(Value)))
		.collect();

	Ok(Substitute::Fn(&Shape.Template, &[], &Pairs, Some(Span)))
}
