//! # Local: emit a crate's own `T!` macro
//!
//! ## What this is
//!
//! The local `L!` form: no tables and no emitter functions, just a
//! `macro_rules!` with one arm per declared shape, so a crate can write its
//! own lexemes without touching the shared lexicon. The macro is `T` by
//! default; `local V` names it `V` so it can sit beside `Factory::T!`.
//!
//! ## Why it exists
//!
//! An Element's local shapes are staged through the same definition grammar
//! as the shared lexicon. Folding them here and emitting macro arms keeps the
//! local surface declarative without adding a second descriptor table.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: the refusal is reported at the shape's own name
//!   span.

use proc_macro2::{Punct, Spacing, Span, TokenStream as Stream, TokenStream};
use quote::quote;
use syn::Ident as SynIdent;

use crate::{
	Declaration::Declaration,
	Dollarize::Fn as Dollarize,
	Folder::Folder,
	Split::Fn as Split,
};

/// Emit a `macro_rules!` template for the declared shapes.
pub(crate) fn Fn(Entry:Vec<Declaration>, Name:Option<SynIdent>) -> TokenStream {
	let (Atom, Shape) = Split(&Entry);

	let Folder = Folder { Atom:&Atom, Shape:&Shape };

	let Dollar = Punct::new('$', Spacing::Alone);

	let Macro_Name =
		Name.unwrap_or_else(|| SynIdent::new("T", Span::call_site()));

	let mut Arm:Vec<Stream> = Vec::new();

	for Shape in &Shape {
		let Name = &Shape.Name;

		let Parameter = &Shape.Parameter;

		let Template = match Folder.Fold(Shape) {
			Ok(Each) => Each,

			Err(Why) => {
				return syn::Error::new(Shape.Name.span(), Why)
					.to_compile_error()
					.into();
			},
		};

		let Parameter_Pattern:Vec<Stream> = Parameter
			.iter()
			.map(|Each| quote! { #Dollar #Each : expr })
			.collect();

		let Pattern = quote! { ( #Name ( #(#Parameter_Pattern),* ) ) };

		let Body = Dollarize(&Template);

		Arm.push(quote! { #Pattern => { #Body }; });
	}

	quote! {
		#[allow(unused_macros)]
		macro_rules! #Macro_Name {
			#(#Arm)*
		}
	}
	.into()
}
