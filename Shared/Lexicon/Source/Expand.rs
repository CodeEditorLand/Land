//! # Lexicon::Expand: expand one call or pipe
//!
//! ## What this is
//!
//! The two call forms `T!` accepts: a named shape call `Name(Arg, ...)` or a
//! pipe `Expr |> Atom |> Atom(Arg, ...)`. A pipe applies atoms first and
//! shapes second to the accumulated pieces, left to right.
//!
//! ## Why it exists
//!
//! The call language is a token grammar, not a Rust expression: `|>` is not
//! an operator and a pipe step may be an atom with no parentheses. Parsing
//! it here over pieces keeps expansion independent of `syn` and makes the
//! refusals name the step or shape that failed.
//!
//! ## What it refuses
//!
//! - An input with no pipe separator and no shape call: names the two forms.
//! - An unknown shape or atom: lists the known names.
//! - A wrong argument count: names the shape or atom and the expected count.
//! - Trailing tokens after a pipe.

use proc_macro2::Span;

use crate::{
	Cursor,
	Folder::{Strip_Paren, Substitute},
	Piece::{Delimiter, Kind, Normalize, Piece},
	Table::Table,
};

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

/// Parse `Name(Arg, ...)` when the whole input is one call.
fn Call_Form(Input:&[Piece]) -> Option<(String, Span, Vec<Vec<Piece>>)> {

	let mut Cursor = Cursor::Struct::New(Input);

	let Name = Cursor.Peek_Ident()?.to_string();

	let Span = Input
		.iter()
		.find_map(|Each| {
			match Each {
				Piece::Leaf(Leaf) if Leaf.Kind == Kind::Ident => {
					Some(Leaf.Span)
				},

				_ => None,
			}
		})
		.unwrap_or_else(proc_macro2::Span::call_site);

	Cursor.Next();

	let Group = Cursor.Eat_Group()?;

	if Group.Delimiter != Delimiter::Parenthesis {
		return None;
	}

	if !Cursor.Done() {
		return None;
	}

	Some((Name, Span, crate::Block::Argument::Fn(&Group.Pieces)))
}

/// Expand one named shape call.
fn Call(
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

/// Find the first top-level `|>` or `Then`.
fn Split_Pipe(Input:&[Piece]) -> Option<(&[Piece], &[Piece])> {

	for Index in 0..Input.len() {
		let Is_Bar = matches!(&Input[Index], Piece::Leaf(Leaf) if Leaf.Text == "|")

			&& matches!(
				Input.get(Index + 1),

				Some(Piece::Leaf(Leaf)) if Leaf.Text == ">"
			);

		let Is_Then = matches!(&Input[Index], Piece::Leaf(Leaf) if Leaf.Kind == Kind::Ident && Leaf.Text == "Then");

		if Is_Bar {
			return Some((&Input[..Index], &Input[Index + 2..]));
		}

		if Is_Then {
			return Some((&Input[..Index], &Input[Index + 1..]));
		}
	}

	None
}

/// Expand a pipe of steps left to right.
fn Pipe(
	Table:&Table,

	Expr:&[Piece],

	Steps:&[Piece],
) -> Result<Vec<Piece>, String> {

	let Steps = Parse_Steps(Steps)?;

	let mut Accumulator = vec![Piece::Group(crate::Piece::Group {
		Delimiter:Delimiter::Parenthesis,

		Pieces:Normalize(Expr),
	})];

	for Step in &Steps {
		if let Some(Atom) = Table.Atom.iter().find(|Each| {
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
			Table.Shape.iter().find(|Each| Each.Name == Step.Name)

		{
			let Expected = Shape.Parameter.len().saturating_sub(1);

			if Step.Argument.len() != Expected {
				return Err(format!(
					"shape `{}` expects {Expected} arguments after the input, \
					 got {}",
					Step.Name,

					Step.Argument.len()
				));
			}

			let mut Pairs:Vec<(String, Vec<Piece>)> =
				vec![(Shape.Parameter[0].clone(), Strip_Paren::Fn(&Accumulator))];

			for (Parameter, Value) in
				Shape.Parameter.iter().skip(1).zip(Step.Argument.iter())

			{
				Pairs.push((Parameter.clone(), Normalize(Value)));
			}

			Accumulator =
				Substitute::Fn(&Shape.Template, &[], &Pairs, Some(Step.Span));
		} else {
			let Known_Atom:Vec<&str> =
				Table.Atom.iter().map(|Each| Each.Name.as_str()).collect();

			let Known_Shape:Vec<&str> =
				Table.Shape.iter().map(|Each| Each.Name.as_str()).collect();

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

/// One parsed pipe step.
struct Step {

	Name:String,

	Span:Span,

	Argument:Vec<Vec<Piece>>,
}

/// Parse the steps after the first pipe separator.
fn Parse_Steps(Steps:&[Piece]) -> Result<Vec<Step>, String> {

	let mut Cursor = Cursor::Struct::New(Steps);

	let mut Output = Vec::new();

	loop {
		let (Name, Span) = match Cursor.Next() {
			Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Ident => {
				(Leaf.Text.clone(), Leaf.Span)
			},

			_ => return Err(String::from("expected a pipe step name")),
		};

		let mut Argument = Vec::new();

		if let Some(Group) = Cursor.Eat_Group() {
			match Group.Delimiter {
				Delimiter::Parenthesis => {
					Argument = crate::Block::Argument::Fn(&Group.Pieces);
				},

				_ => {
					return Err(format!(
						"pipe step `{Name}` arguments must be in `( ... )`"
					));
				},
			}
		}

		Output.push(Step { Name, Span, Argument });

		let Is_Bar = Cursor.Peek_Text("|")

			&& matches!(
				Cursor.Peek_N(1),

				Some(Piece::Leaf(Leaf)) if Leaf.Text == ">"
			);

		if Is_Bar {
			Cursor.Eat_Text("|");

			Cursor.Eat_Text(">");
		} else if Cursor.Eat_Ident("Then") {
		} else {
			break;
		}
	}

	match Cursor.Done() {
		true => Ok(Output),

		false => Err(String::from("trailing tokens after the pipe")),
	}
}
