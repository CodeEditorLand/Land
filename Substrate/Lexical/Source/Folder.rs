//! # Lexical::Folder: fold a shape into its template
//!
//! ## Contract
//!
//! - A shape body MUST fold into one template: `quote { ... }` as written, or a
//!   pipe of atoms/shapes composed left to right with `#Input`/`#Param` holes
//!   substituted at every step.
//! - A pipe not starting with a parameter, an unknown atom/shape, or a step
//!   with wrong arity MUST be refused; cycles and deep chains MUST be refused
//!   with a named path.
//!
//! ## Limits
//!
//! - One template per shape; substitution helpers live here because the folder
//!   is their only caller.
//! - Folding happens at compile time.
//! - A shape that folds into itself, or deeper than 64.

use crate::{
	Block::{Body, Declaration, Step},
	Index::Index,
	Piece::{Delimiter, Group, Piece},
};

pub mod Argument;

pub mod Composition;

pub mod Hole;

pub mod Strip_Paren;

pub mod Substitute;

/// The deepest shape-of-shapes fold the compiler follows.
const Max_Depth:usize = 64;

/// Resolve a block's shapes against its atoms.
pub struct Folder<'a> {

	/// The atom declarations.
	pub Atom:&'a [Declaration],

	/// The shape declarations, in `ID` order.
	pub Shape:&'a [&'a Declaration],

	/// Name-to-declaration lookup built once for this block.
	pub Lookup:Index<'a>,
}

impl<'a> Folder<'a> {

	/// Build a folder and its lookup index.
	pub fn New(Atom:&'a [Declaration], Shape:&'a [&'a Declaration]) -> Self {
		let Lookup = Index::New(Atom, Shape);

		Self { Atom, Lookup, Shape }
	}

	/// The template of one shape, composed from atoms and shapes.
	pub fn Fold(&self, Shape:&Declaration) -> Result<Vec<Piece>, String> {
		self.Resolve(Shape, &mut Vec::new())
	}

	fn Resolve(
		&self,

		Shape:&Declaration,

		Stack:&mut Vec<String>,
	) -> Result<Vec<Piece>, String> {
		let Name = Shape.Name.clone();

		if Stack.iter().any(|Each| Each == &Name) {
			let mut Path = Stack.clone();

			Path.push(Name.clone());

			return Err(format!(
				"shape `{Name}` folds into itself: {}",

				Path.join(" -> ")
			));
		}

		if Stack.len() >= Max_Depth {
			return Err(format!(
				"shape `{Name}` exceeds the fold depth of {Max_Depth}"
			));
		}

		Stack.push(Name);

		let Output = match &Shape.Body {
			Body::Template(Template) => Ok(Template.clone()),

			Body::Pipe(Step_List) => self.Compose(Shape, Step_List, Stack),
		};

		Stack.pop();

		Output
	}

	fn Compose(
		&self,

		Shape:&Declaration,

		Step_List:&[Step],

		Stack:&mut Vec<String>,
	) -> Result<Vec<Piece>, String> {
		let Some(First) = Step_List.first() else {
			return Err(format!("shape `{}` has an empty pipe", Shape.Name));
		};

		if !First.Argument.is_empty() {
			return Err(format!(
				"pipe of `{}` must start with a parameter, not `{}(...)`",

				Shape.Name, First.Name
			));
		}

		if !Shape.Parameter.iter().any(|Each| Each == &First.Name) {
			return Err(format!(
				"pipe of `{}` must start with a parameter, got `{}`",

				Shape.Name, First.Name
			));
		}

		let mut Accumulator = vec![Piece::Group(Group {
			Delimiter:Delimiter::Parenthesis,

			Pieces:Hole::Fn(&First.Name),
		})];

		for Step in &Step_List[1..] {
			if let Some(Atom) =
				self.Lookup.Atom(Step.Name.as_str(), Step.Argument.len())

			{
				let Body::Template(Template) = &Atom.Body else {
					return Err(format!(
						"atom `{}` must be a `quote {{ ... }}` template",

						Atom.Name
					));
				};

				Accumulator = Substitute::Fn(
					Template,

					&Accumulator,

					&{
						let Eliminated:Vec<(String, Vec<Piece>)> = Atom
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
				if Folded.Parameter.is_empty() {
					return Err(format!(
						"shape `{}` has no parameter to bind the pipe input",

						Step.Name
					));
				}

				let Expected = Folded.Parameter.len() - 1;

				if Step.Argument.len() != Expected {
					return Err(format!(
						"shape `{}` expects {Expected} arguments after the \
						 input, got {}",
						Step.Name,

						Step.Argument.len()
					));
				}

				let Template = self.Resolve(Folded, Stack)?;

				let mut Argument_List:Vec<(String, Vec<Piece>)> = vec![(
					Folded.Parameter[0].clone(),

					Strip_Paren::Fn(&Accumulator),
				)];

				for (Parameter, Value) in
					Folded.Parameter.iter().skip(1).zip(Step.Argument.iter())

				{
					Argument_List
						.push((Parameter.clone(), Argument::Fn(Value, Shape)));
				}

				Accumulator =
					Substitute::Fn(&Template, &[], &Argument_List, None);
			} else if let Some(List) = self.Lookup.Atom.get(Step.Name.as_str())

			{
				let Arity:Vec<String> = List
					.iter()
					.map(|Each| Each.Parameter.len().to_string())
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

					Shape.Name, Step.Name
				));
			}
		}

		Ok(Accumulator)
	}
}
