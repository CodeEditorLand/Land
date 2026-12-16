//! # FactoryMacro: the in-memory proc-macro face of Factory
//!
//! ## What this is
//!
//! `T!` expands the shared lexicon through `Factory`/`Lexicon`; `Local!`
//! expands a crate's local `L! { local V ... }` block through the same engine;
//! `L!` emits the forwarding `macro_rules! V` wrapper; `reference!` derives the
//! how-to from the compiled table.
//!
//! ## Why it exists
//!
//! rust-analyzer expands proc macros in memory, so authored files using `T!`,
//! `Local!`, `L!` and pipes get normal Rust highlighting, type hints and clicks
//! on Rust tokens; template tokens carry the call-site shape/atom span.
//!
//! ## What it refuses
//!
//! - Any unknown shape/atom, wrong arity or malformed pipe from Lexicon.
//! - A local lexicon file with no matching `L! { local <Name> ... }` block.
//! - A non-local `L!` block (the shared lexicon lives in Factory::Definition).

#![allow(non_snake_case, non_upper_case_globals)]

use proc_macro::TokenStream;
use proc_macro2::{
	Ident as Pm_Ident,
	Literal as Pm_Literal,
	Punct as Pm_Punct,
	Spacing as Pm_Spacing,
	Span,
	TokenStream as Stream,
};
use quote::quote;
use Lexicon::Piece::{From_Stream, Piece, To_Stream};

mod Local;

#[cfg(test)]
mod Test;

/// Compile the shared lexicon from its definition file.
fn Global_Table() -> Result<Lexicon::Table::Table, String> {
	Ok(Factory::Global::Compile())
}

fn Compile_Error(Why:String) -> TokenStream {
	let Literal = Pm_Literal::string(&Why);

	quote! { compile_error!(#Literal) }.into()
}

/// Expand one lexeme call or pipe through the shared lexicon.
#[proc_macro]
pub fn T(Input:TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	match Global_Table().and_then(|Table| Table.Expand(&From_Stream(Stream))) {
		Ok(Output) => To_Stream(&Output).into(),

		Err(Why) => Compile_Error(Why),
	}
}

/// Expand one local lexeme call `Local!(V, Name(...))`.
#[proc_macro]
pub fn Local(Input:TokenStream) -> TokenStream { Local::Fn(Input) }

/// Emit the shared lexicon's reference table (derived from the table).
#[proc_macro]
pub fn reference(_Input:TokenStream) -> TokenStream {
	match Global_Table() {
		Ok(Table) => {
			let Literal = Pm_Literal::string(&Table.Reference());

			quote! { pub const Reference:&str = #Literal; }.into()
		},

		Err(Why) => Compile_Error(Why),
	}
}

/// Compile a local `L! { local V ... }` block into a forwarding wrapper.
#[proc_macro]
pub fn L(Input:TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	let Pieces = From_Stream(Stream);

	match Define(&Pieces) {
		Ok(Output) => Output.into(),

		Err(Why) => Compile_Error(Why),
	}
}

fn Define(Pieces:&[Piece]) -> Result<Stream, String> {
	let Block = Lexicon::Block::Fn(Pieces)?;

	if !Block.Local {
		return Err(String::from(
			"FactoryMacro::L! accepts only `L! { local ... }`; the shared \
			 lexicon lives in Factory::Definition",
		));
	}

	let Table = Lexicon::Table::From_Block(Block)?;

	let Macro_Name =
		Pm_Ident::new(Table.Name.as_deref().unwrap_or("T"), Span::call_site());

	let Tokens = Pm_Ident::new("Tokens", Span::call_site());

	let Dollar = Pm_Punct::new('$', Pm_Spacing::Alone);

	Ok(quote! {
		#[allow(unused_macros)]
		macro_rules! #Macro_Name {
			( #Dollar ( #Dollar #Tokens : tt ) * ) => {
				::FactoryMacro::Local!( #Macro_Name , #Dollar ( #Dollar #Tokens ) * )
			};
		}
	})
}
