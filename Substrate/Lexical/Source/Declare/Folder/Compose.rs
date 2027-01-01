//! # Lexical::Declare::Folder::Compose: Compose

impl<'a> super::DeclareFolder<'a> {
	pub(in crate::Declare::Folder) fn Compose(
		&self,

		Shape: &Declaration,

		Step_List: &[Step],

		Stack: &mut Vec<String>,
	) -> Result<Vec<Piece>, String> {
		let Some(First) = Step_List.first() else {
			return Err(format!(
				"shape `{}` has an empty pipe",
				Shape.Body.Name
			));
		};

		if !First.Argument.is_empty() {
			return Err(format!(
				"pipe of `{}` must start with a parameter, not `{}(...)`",
				Shape.Body.Name, First.Name
			));
		}

		if !Shape.Body.Parameter.iter().any(|Each| Each == &First.Name) {
			return Err(format!(
				"pipe of `{}` must start with a parameter, got `{}`",
				Shape.Body.Name, First.Name
			));
		}

		let mut Accumulator = vec![Piece::Group(Group {
			Delimiter: Delimiter::Parenthesis,

			Pieces: Hole::Fn(&First.Name),
		})];

		for Step in &Step_List[1..] {
			if let Some(Atom) =
				self.Lookup.Atom(Step.Name.as_str(), Step.Argument.len())
			{
				let Body::Template(Template) = &Atom.Body.Body else {
					return Err(format!(
						"atom `{}` must be a `quote {{ ... }}` template",
						Atom.Body.Name
					));
				};

				Accumulator = Substitute::Fn(
					Template,
					&Accumulator,
					&{
						let Eliminated: Vec<(String, Vec<Piece>)> = Atom
							.Body
							.Parameter
							.iter()
							.zip(Step.Argument.iter())
							.map(|(Parameter, Value)| {
								(Parameter.clone(), Argument::Fn(Value, Shape))
							})
							.collect();

						Eliminated
					},
					None,
				);
			} else if let Some(Folded) = self.Lookup.Shape(Step.Name.as_str()) {
				if Folded.Body.Parameter.is_empty() {
					return Err(format!(
						"shape `{}` has no parameter to bind the pipe input",
						Step.Name
					));
				}

				let Expected = Folded.Body.Parameter.len() - 1;

				if Step.Argument.len() != Expected {
					return Err(format!(
						"shape `{}` expects {Expected} arguments after the \
						 input, got {}",
						Step.Name,
						Step.Argument.len()
					));
				}

				let Template = self.Resolve(Folded, Stack)?;

				let mut Argument_List: Vec<(String, Vec<Piece>)> = vec![(
					Folded.Body.Parameter[0].clone(),
					Strip_Paren::Fn(&Accumulator),
				)];

				for (Parameter, Value) in Folded
					.Body
					.Parameter
					.iter()
					.skip(1)
					.zip(Step.Argument.iter())
				{
					Argument_List
						.push((Parameter.clone(), Argument::Fn(Value, Shape)));
				}

				Accumulator =
					Substitute::Fn(&Template, &[], &Argument_List, None);
			} else if let Some(List) = self.Lookup.Atom.get(Step.Name.as_str())
			{
				let Arity: Vec<String> = List
					.iter()
					.map(|Each| Each.Body.Parameter.len().to_string())
					.collect();

				return Err(format!(
					"atom `{}` expects {} arguments, got {}",
					Step.Name,
					Arity.join(" or "),
					Step.Argument.len()
				));
			} else {
				return Err(format!(
					"shape `{}` pipes into unknown atom or shape `{}`",
					Shape.Body.Name, Step.Name
				));
			}
		}

		Ok(Accumulator)
	}
}

use crate::{
	Declare::{
		Block::{
			Body::BlockBodyEnumType as Body,
			Declaration::BlockDeclaration as Declaration,
			Step::BlockStepRow as Step,
		},
		Folder::{Argument, Hole, Strip_Paren, Substitute},
	},
	Lexeme::Piece::{
		LexemePiece as Piece,
		Token::Delimiter::TokenDelimiter as Delimiter,
		Tree::Group::TreeGroup as Group,
	},
};
