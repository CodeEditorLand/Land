//! # Expand::Pipe: expand a call-site pipe
//!
//! ## What this is
//!
//! Splits the input at the first `|>` or `Then`, parses the leading
//! expression and each step, and folds the steps left to right: a step that
//! names an atom applies it, a step that names a shape binds the accumulated
//! input to the shape's first parameter.
//!
//! ## Why it exists
//!
//! A developer can compose granular atoms directly without declaring a shape.
//! The resolution order (atom first, shape second) mirrors the definition
//! folder, so `T!(Param |> Texted("k", ""))` equals `T!(Texted(Param, "k",
//! ""))`.
//!
//! ## What it refuses
//!
//! - An input with no pipe separator: names the two accepted forms.
//! - An unknown atom or shape in a pipe: lists the known atoms and shapes.
//! - A shape step with the wrong number of arguments after the input.

use proc_macro2::{Span, TokenStream as Stream};
use quote::quote;
use syn::Expr;

use crate::Invocation::Call;
use crate::Pipe::Pipe;
use crate::SplitPipe::Fn as Split_Pipe;

/// A call-site pipe: `Expr |> Atom |> Atom(Arg, ...) |> ...` or a shape step.
pub(crate) fn Fn(Input:&Stream) -> syn::Result<Stream> {
	let Some((Input_Stream, Step_Stream)) = Split_Pipe(Input) else {
		return Err(syn::Error::new(
			Span::call_site(),
			"T! takes one shape call `Name(Arg, ...)` or a pipe `Expr |> Atom \
			 |> ...`",
		));
	};

	let Expr:Expr = syn::parse2(Input_Stream)?;

	let Parsed = syn::parse2::<Pipe>(Step_Stream)?;

	let mut Accumulator = quote! { (#Expr) };

	let mut First = true;

	for Step in &Parsed.0 {
		let Name = Step.Name.to_string();

		if let Some(Found) = crate::Atom.iter().find(|Each| {
			Each.Name == Name && Each.Parameter.len() == Step.Argument.len()
		}) {
			Accumulator =
				(Found.Emit)(&Accumulator, &Step.Argument, Step.Name.span())
					.map_err(|Why| syn::Error::new(Step.Name.span(), Why))?;
		} else if let Some(Found) =
			crate::Shape.iter().find(|Each| Each.Name == Name)
		{
			let Expected = Found.Parameter.len().saturating_sub(1);

			if Step.Argument.len() != Expected {
				return Err(syn::Error::new(
					Step.Name.span(),
					format!(
						"shape `{Name}` expects {Expected} arguments after \
						 the input, got {}",
						Step.Argument.len()
					),
				));
			}

			let Input_Expr:Expr = if First {
				Expr.clone()
			} else {
				syn::parse2(Accumulator.clone()).map_err(|Why| {
					syn::Error::new(Step.Name.span(), Why.to_string())
				})?
			};

			let mut Argument:Vec<Expr> = vec![Input_Expr];

			Argument.extend(Step.Argument.iter().cloned());

			let Call = Call { Name:Step.Name.clone(), Argument };

			Accumulator = (Found.Emit)(&Call)
				.map_err(|Why| syn::Error::new(Step.Name.span(), Why))?;
		} else {
			let Known_Atom:Vec<&str> =
				crate::Atom.iter().map(|Each| Each.Name).collect();

			let Known_Shape:Vec<&str> =
				crate::Shape.iter().map(|Each| Each.Name).collect();

			return Err(syn::Error::new(
				Step.Name.span(),
				format!(
					"unknown atom or shape `{Name}` in pipe; known atoms: {}; \
					 known shapes: {}",
					Known_Atom.join(", "),
					Known_Shape.join(", ")
				),
			));
		}

		First = false;
	}

	Ok(Accumulator)
}
