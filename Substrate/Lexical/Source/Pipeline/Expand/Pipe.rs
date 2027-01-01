//! # Lexical::Pipeline::Expand::Pipe: Pipe

/// Expand a pipe of steps left to right.
pub(in crate::Pipeline::Expand) fn Fn(
	Table:&Table,

	Expr:&[Piece],

	Steps:&[Piece],
) -> Result<Vec<Piece>, String> {

	let Steps = Parse_Steps(Steps)?;

	let mut Accumulator =
		vec![Piece::Group(crate::Lexeme::Piece::Tree::Group::TreeGroup {
			Delimiter:Delimiter::Parenthesis,

			Pieces:Normalize(Expr),
		})];

	for Step in &Steps {
		if let Some(Atom) = Table.Body.Atom.iter().find(|Each| {
			Each.Name == Step.Name
				&& Each.Parameter.len() == Step.Argument.len()
		}) {
			let Pairs:Vec<(String, Vec<Piece>)> = Atom
				.Parameter
				.iter()
				.zip(Step.Argument.iter())
				.map(|(Parameter, Value)| (Parameter.clone(), Normalize(Value)))
				.collect();

			Accumulator = Substitute::Fn(
				&Atom.Template,

				&Accumulator,

				&Pairs,

				Some(Step.Span),
			);
		} else if let Some(Shape) =
			Table.Body.Shape.iter().find(|Each| Each.Name == Step.Name)

		{
			if Shape.Parameter.is_empty() {
				return Err(format!(
					"shape `{}` has no parameter to bind the pipe input",

					Step.Name
				));
			}

			let Expected = Shape.Parameter.len().saturating_sub(1);

			if Step.Argument.len() != Expected {
				return Err(format!(
					"shape `{}` expects {Expected} arguments after the input, \
					 got {}",
					Step.Name,

					Step.Argument.len()
				));
			}

			let mut Pairs:Vec<(String, Vec<Piece>)> = vec![(
				Shape.Parameter[0].clone(),

				Strip_Paren::Fn(&Accumulator),
			)];

			for (Parameter, Value) in
				Shape.Parameter.iter().skip(1).zip(Step.Argument.iter())

			{
				Pairs.push((Parameter.clone(), Normalize(Value)));
			}

			Accumulator =
				Substitute::Fn(&Shape.Template, &[], &Pairs, Some(Step.Span));
		} else if let Some(Atom) =
			Table.Body.Atom.iter().find(|Each| Each.Name == Step.Name)

		{
			let Arity:Vec<String> = Table
				.Body
				.Atom
				.iter()
				.filter(|Each| Each.Name == Step.Name)
				.map(|Each| Each.Parameter.len().to_string())
				.collect();

			return Err(format!(
				"atom `{}` expects {} arguments, got {}",

				Step.Name,

				Arity.join(" or "),

				Step.Argument.len()
			));
		} else {
			let Known_Atom:Vec<&str> = Table
				.Body
				.Atom
				.iter()
				.map(|Each| Each.Name.as_str())
				.collect();

			let Known_Shape:Vec<&str> = Table
				.Body
				.Shape
				.iter()
				.map(|Each| Each.Name.as_str())
				.collect();

			return Err(format!(
				"unknown atom or shape `{}` in pipe; known atoms: {}; known \
				 shapes: {}",
				Step.Name,

				Known_Atom.join(", "),

				Known_Shape.join(", ")
			));
		}
	}

	Ok(Accumulator)
}

use proc_macro2::Span;

use crate::{
	Declare::Folder::{Strip_Paren, Substitute},
	Lexeme::Piece::{
		LexemePiece as Piece,
		Text::Normalize::Fn as Normalize,
		Token::Delimiter::TokenDelimiter as Delimiter,
	},
	Pipeline::{
		Expand::{Parse_Steps::Fn as Parse_Steps, Step::ExpandStepRow as Step},
		Table::PipelineTable as Table,
	},
};
