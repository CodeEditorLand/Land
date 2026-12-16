//! # Global: emit the shared lexicon tables
//!
//! ## What this is
//!
//! The global `L!` form: for every atom it emits an `Atom_<Name>` function
//! and a `Atom` row; for every shape in declaration order it emits an emitter
//! function and a `Shape` row carrying its stable `Id`.
//!
//! ## Why it exists
//!
//! The expansion macro reads a `const` descriptor table and calls one function
//! pointer per shape. Generating both from one declaration block is what makes
//! the table and the emitters one construction rather than two.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: the refusal is reported at the shape's own
//!   name span, with the cycle path or the fold error.

use proc_macro2::{TokenStream as Stream, TokenStream};
use quote::{ToTokens, quote};
use syn::Ident as SynIdent;

use crate::Declaration::{Body, Declaration};
use crate::Folder::Folder;
use crate::Split::Fn as Split;

/// Emit the emitter functions, the descriptor rows and the two consts.
pub(crate) fn Fn(Entry:Vec<Declaration>) -> TokenStream {
	let (Atom, Shape) = Split(&Entry);

	let Folder = Folder { Atom:&Atom, Shape:&Shape };

	let mut Atom_Function:Vec<Stream> = Vec::new();

	let mut Atom_Row:Vec<Stream> = Vec::new();

	for Atom in &Atom {
		let Name = &Atom.Name;

		let Name_Text = Name.to_string();

		let Function_Name =
			SynIdent::new(&format!("Atom_{Name_Text}"), Name.span());

		let Parameter = &Atom.Parameter;

		let Count = Parameter.len();

		let Body::Template(Template) = &Atom.Body else {
			unreachable!()
		};

		Atom_Function.push(quote! {
			fn #Function_Name(Input:&Stream, Argument:&[Expr], Span:Span) -> Result<Stream, String> {
				if Argument.len() != #Count {
					return Err(format!(
						"atom `{}` expects {} arguments, got {}",
						#Name_Text,
						#Count,
						Argument.len()
					));
				}

				let [#(#Parameter),*] = Argument else {
					unreachable!()
				};

				Ok(quote_spanned! { Span=> #Template })
			}
		});

		let Parameter_Name:Vec<String> =
			Parameter.iter().map(|Each| Each.to_string()).collect();

		Atom_Row.push(quote! {
			Atom { Name:#Name_Text, Parameter:&[#(#Parameter_Name),*], Emit:#Function_Name }
		});
	}

	let mut Function:Vec<Stream> = Vec::new();

	let mut Row:Vec<Stream> = Vec::new();

	for (Index, Shape) in Shape.iter().enumerate() {
		let Name = &Shape.Name;

		let Name_Text = Name.to_string();

		let Parameter = &Shape.Parameter;

		let Count = Parameter.len();

		let Template = match Folder.Fold(Shape) {
			Ok(Each) => Each,

			Err(Why) => {
				return syn::Error::new(Shape.Name.span(), Why)
					.to_compile_error()
					.into();
			},
		};

		let ID = (Index + 1) as u16;

		Function.push(quote! {
			fn #Name(Call:&Call) -> Result<Stream, String> {
				let [#(#Parameter),*] = Take(Call, #Count)? else {
					unreachable!()
				};

				let Span = Call.Name.span();

				Ok(quote_spanned! { Span=> #Template })
			}
		});

		let Parameter_Name:Vec<String> =
			Parameter.iter().map(|Each| Each.to_string()).collect();

		let Composition = match &Shape.Body {
			Body::Template(_) => String::from("template"),

			Body::Pipe(Step_List) => {
				Step_List
					.iter()
					.map(|Step| {
						let Argument:Vec<String> = Step
							.Argument
							.iter()
							.map(|Each| Each.to_token_stream().to_string())
							.collect();

						if Argument.is_empty() {
							Step.Name.to_string()
						} else {
							format!("{}({})", Step.Name, Argument.join(", "))
						}
					})
					.collect::<Vec<String>>()
					.join(" |> ")
			},
		};

		Row.push(quote! {
			Shape {
				ID:#ID,
				Name:#Name_Text,
				Parameter:&[#(#Parameter_Name),*],
				Composition:#Composition,
				Emit:#Name,
			}
		});
	}

	quote! {
		#(#Atom_Function)*

		#(#Function)*

		const Atom:&[Atom] = &[#(#Atom_Row),*];

		const Shape:&[Shape] = &[#(#Row),*];
	}
	.into()
}
