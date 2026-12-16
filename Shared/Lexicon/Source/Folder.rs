//! # Lexicon::Folder: fold a shape into its template
//!
//! ## What this is
//!
//! Resolves a shape's body into one template of pieces: a `quote { ... }`
//! body as written, or a pipe of atoms and shapes composed left to right with
//! `#Input` / `#Param` holes substituted at every step.
//!
//! ## Why it exists
//!
//! A shape may be written in terms of other shapes; folding them at compile
//! time gives one template per shape and refuses cycles and deep chains with
//! a named path. The substitution helpers (`Substitute`, `Argument`,
//! `Strip_Paren`, `Hole`) live here because the folder is their only caller.
//!
//! ## What it refuses
//!
//! - A pipe that does not start with a parameter.
//! - An unknown atom or shape in a pipe.
//! - A step with the wrong number of arguments.
//! - A shape that folds into itself, or deeper than 64.


use proc_macro2::Span;

use crate::{
	Block::{Body, Declaration, Step},
	Piece::{Delimiter, Group, Kind, Leaf, Normalize, Piece, Trim},
	Render,
};

/// The deepest shape-of-shapes fold the compiler follows.
const Max_Depth:usize = 64;

/// Resolve a block's shapes against its atoms.
pub struct Folder<'a> {
	/// The atom declarations.
	pub Atom:&'a [Declaration],

	/// The shape declarations, in `ID` order.
	pub Shape:&'a [&'a Declaration],
}

impl Folder<'_> {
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

			Pieces:Hole(&First.Name),
		})];

		for Step in &Step_List[1..] {
			if let Some(Atom) = self.Atom.iter().find(|Each| {
				Each.Name == Step.Name
					&& Each.Parameter.len() == Step.Argument.len()
			}) {
				let Body::Template(Template) = &Atom.Body else {
					unreachable!()
				};

				let Argument_List:Vec<(String, Vec<Piece>)> = Atom
					.Parameter
					.iter()
					.zip(Step.Argument.iter())
					.map(|(Parameter, Value)| {
						(Parameter.clone(), Argument(Value, Shape))
					})
					.collect();

				Accumulator =
					Substitute(Template, &Accumulator, &Argument_List, None);
			} else if let Some(Folded) =
				self.Shape.iter().copied().find(|Each| Each.Name == Step.Name)
			{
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
					Strip_Paren(&Accumulator),
				)];

				for (Parameter, Value) in
					Folded.Parameter.iter().skip(1).zip(Step.Argument.iter())
				{
					Argument_List
						.push((Parameter.clone(), Argument(Value, Shape)));
				}

				Accumulator = Substitute(&Template, &[], &Argument_List, None);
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

/// Build the `#Name` hole pieces a template interpolates.
pub fn Hole(Name:&str) -> Vec<Piece> {
	vec![Piece::Leaf(Leaf::Punct("#")), Piece::Leaf(Leaf::Ident(Name))]
}

/// Replace `#Input` and `#Param` holes in a template.
pub fn Substitute(
	Template:&[Piece],

	Input:&[Piece],

	Argument:&[(String, Vec<Piece>)],

	Stamp:Option<Span>,
) -> Vec<Piece> {
	let mut Output = Vec::new();

	let mut Index = 0usize;

	while Index < Template.len() {
		match &Template[Index] {
			Piece::Leaf(Leaf) if Leaf.Text == "#" => {
				let mut Next = Index + 1;

				loop {
					match Template.get(Next) {
						Some(Piece::Leaf(Leaf)) if Leaf.Trivia() => {
							Next += 1;
						},

						_ => break,
					}
				}

				if let Some(Piece::Leaf(Leaf)) = Template.get(Next) {
					if Leaf.Kind == Kind::Ident {
						let Name = Leaf.Text.as_str();

						if Name == "Input" {
							Output.extend(Input.iter().cloned());

							Index = Next + 1;

							continue;
						}

						if let Some((_, Replacement)) =
							Argument.iter().find(|(Each, _)| Each == Name)
						{
							Output.extend(Replacement.iter().cloned());

							Index = Next + 1;

							continue;
						}
					}
				}

				let mut Token = Template[Index].clone();

				if let (Some(Span), Piece::Leaf(Leaf)) = (Stamp, &mut Token) {
					Leaf.Span = Span;
				}

				Output.push(Token);

				Index += 1;
			},

			Piece::Group(Group) => {
				Output.push(Piece::Group(crate::Piece::Group {
					Delimiter:Group.Delimiter,

					Pieces:Substitute(&Group.Pieces, Input, Argument, Stamp),
				}));

				Index += 1;
			},

			Other => {
				let mut Token = Other.clone();

				if let (Some(Span), Piece::Leaf(Leaf)) = (Stamp, &mut Token) {
					Leaf.Span = Span;
				}

				Output.push(Token);

				Index += 1;
			},
		}
	}

	Output
}

/// Drop one redundant outer parenthesis pair around an accumulated input.
pub fn Strip_Paren(Input:&[Piece]) -> Vec<Piece> {
	let Trimmed = Trim(Input);

	if Trimmed.len() == 1 {
		if let Piece::Group(Group) = &Trimmed[0] {
			if Group.Delimiter == Delimiter::Parenthesis {
				return Group.Pieces.clone();
			}
		}
	}

	Trimmed
}

/// Pass a pipe argument into a step: a shape parameter becomes a hole, any
/// other expression passes through trimmed.
pub fn Argument(Value:&[Piece], Shape:&Declaration) -> Vec<Piece> {
	let Trimmed = Normalize(Value);

	let Significant:Vec<&Piece> = Trimmed
		.iter()
		.filter(|Each| !matches!(Each, Piece::Leaf(Leaf) if Leaf.Trivia()))
		.collect();

	if Significant.len() == 1 {
		if let Piece::Leaf(Leaf) = Significant[0] {
			if Leaf.Kind == Kind::Ident
				&& Shape.Parameter.iter().any(|Each| Each == &Leaf.Text)
			{
				return Hole(&Leaf.Text);
			}
		}
	}

	Trimmed
}

/// The composition text of a shape's body for the reference table.
pub fn Composition(Body:&Body) -> String {
	match Body {
		Body::Template(_) => String::from("template"),

		Body::Pipe(Step_List) => {
			Step_List
				.iter()
				.map(|Step| {
					let Argument:Vec<String> = Step
						.Argument
						.iter()
						.map(|Each| Render::Text(Each))
						.collect();

					match Argument.is_empty() {
						true => Step.Name.clone(),

						false => {
							format!("{}({})", Step.Name, Argument.join(", "))
						},
					}
				})
				.collect::<Vec<String>>()
				.join(" |> ")
		},
	}
}
