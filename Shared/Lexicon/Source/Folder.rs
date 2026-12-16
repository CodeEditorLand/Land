//! # Folder: fold a shape into its template
//!
//! ## What this is
//!
//! The recursive resolver behind `L!`: a shape's body is a template or a pipe
//! of atoms and shapes, and a pipe step that names a shape folds that shape's
//! first parameter onto the accumulated input and its remaining parameters
//! onto the step's arguments.
//!
//! ## Why it exists
//!
//! The definition language is compositional (`Owned = Value |> Texted(Key,
//! Fallback) |> Genic`). One folder resolves every reference at compile time,
//! refuses a cycle with its path and caps the fold depth, so the emitted
//! tokens are a pure function of the declaration block.
//!
//! ## What it refuses
//!
//! - A pipe that does not start with a parameter.
//! - An unknown atom or shape in a pipe.
//! - A step with the wrong number of arguments.
//! - A shape that folds into itself (the error names the path), or a fold
//!   deeper than 64.
//!
//! Implementation detail: `Max_Depth`, `Resolve` and `Compose` are the
//! folder's own; `Fold` is the entry `Global` and `Local` call.

use proc_macro2::TokenStream as Stream;
use quote::quote;

use crate::Argument::Fn as Argument;
use crate::Declaration::{Body, Declaration, Step};
use crate::Hole::Fn as Hole;
use crate::StripParen::Fn as Strip_Paren;
use crate::Substitute::Fn as Substitute;

/// The deepest shape-of-shapes fold the compiler follows.
const Max_Depth:usize = 64;

/// Resolve a block's shapes against its atoms, folding shape steps
/// recursively until atoms and templates produce the tokens.
pub(crate) struct Folder<'a> {
	pub(crate) Atom:&'a [Declaration],

	pub(crate) Shape:&'a [&'a Declaration],
}

impl Folder<'_> {
	/// The template of one shape, composed from atoms and shapes.
	pub(crate) fn Fold(&self, Shape:&Declaration) -> Result<Stream, String> {
		self.Resolve(Shape, &mut Vec::new())
	}

	/// Compose a shape, refusing a cycle by path and a fold beyond the cap.
	fn Resolve(
		&self,
		Shape:&Declaration,
		Stack:&mut Vec<String>,
	) -> Result<Stream, String> {
		let Name = Shape.Name.to_string();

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

	/// Compose a pipe of atoms and shapes into one template.
	fn Compose(
		&self,
		Shape:&Declaration,
		Step_List:&[Step],
		Stack:&mut Vec<String>,
	) -> Result<Stream, String> {
		let Some(First) = Step_List.first() else {
			return Err(format!("shape `{}` has an empty pipe", Shape.Name));
		};

		if !First.Argument.is_empty() {
			return Err(format!(
				"pipe of `{}` must start with a parameter, not `{}(...)`",
				Shape.Name, First.Name
			));
		}

		let First_Name = First.Name.to_string();

		if !Shape.Parameter.iter().any(|Each| Each.to_string() == First_Name) {
			return Err(format!(
				"pipe of `{}` must start with a parameter, got `{First_Name}`",
				Shape.Name
			));
		}

		let First_Hole = Hole(&First.Name);

		let mut Accumulator = quote! { ( #First_Hole ) };

		for Step in &Step_List[1..] {
			let Step_Name = Step.Name.to_string();

			if let Some(Atom) = self.Atom.iter().find(|Each| {
				Each.Name == Step.Name
					&& Each.Parameter.len() == Step.Argument.len()
			}) {
				if Atom.Parameter.len() != Step.Argument.len() {
					return Err(format!(
						"atom `{Step_Name}` expects {} arguments, got {}",
						Atom.Parameter.len(),
						Step.Argument.len()
					));
				}

				let Body::Template(Template) = &Atom.Body else {
					unreachable!()
				};

				let Argument_List:Vec<(String, Stream)> = Atom
					.Parameter
					.iter()
					.zip(Step.Argument.iter())
					.map(|(Parameter, Value)| {
						(Parameter.to_string(), Argument(Value, Shape))
					})
					.collect();

				Accumulator =
					Substitute(Template, &Accumulator, &Argument_List);
			} else if let Some(Folded) =
				self.Shape.iter().copied().find(|Each| Each.Name == Step.Name)
			{
				if Folded.Parameter.is_empty() {
					return Err(format!(
						"shape `{Step_Name}` has no parameter to bind the \
						 pipe input"
					));
				}

				let Expected = Folded.Parameter.len() - 1;

				if Step.Argument.len() != Expected {
					return Err(format!(
						"shape `{Step_Name}` expects {Expected} arguments \
						 after the input, got {}",
						Step.Argument.len()
					));
				}

				let Template = self.Resolve(Folded, Stack)?;

				let mut Argument_List:Vec<(String, Stream)> = vec![(
					Folded.Parameter[0].to_string(),
					Strip_Paren(&Accumulator),
				)];

				for (Parameter, Value) in
					Folded.Parameter.iter().skip(1).zip(Step.Argument.iter())
				{
					Argument_List
						.push((Parameter.to_string(), Argument(Value, Shape)));
				}

				Accumulator =
					Substitute(&Template, &Stream::new(), &Argument_List);
			} else {
				return Err(format!(
					"shape `{}` pipes into unknown atom or shape `{Step_Name}`",
					Shape.Name
				));
			}
		}

		Ok(Accumulator)
	}
}
