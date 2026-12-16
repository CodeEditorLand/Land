//! # FactoryMacro: the in-memory proc-macro face of Factory
//!
//! ## What this is
//!
//! `T!` expands the shared lexicon (`Factory/Source/Definition.rs`) through
//! `LexiconCore`; `Local!` expands a crate's local `L! { local V ... }` block
//! through the same engine; `reference!` derives the how-to from the compiled
//! table.
//!
//! ## Why it exists
//!
//! rust-analyzer expands proc macros in memory, so authored files using `T!`,
//! `Local!` and pipes get normal Rust highlighting, type hints and clicks on
//! Rust tokens; template tokens are stamped with the call-site shape/atom span.
//!
//! ## What it refuses
//!
//! - Any unknown shape/atom, wrong arity or malformed pipe from LexiconCore.
//! - A local lexicon file with no matching `L! { local <Name> ... }` block.

#![allow(non_snake_case, non_upper_case_globals)]

use proc_macro::TokenStream;
use proc_macro2::{Literal as Pm_Literal, TokenStream as Stream};
use quote::quote;

use LexiconCore::Piece::{From_Stream, To_Stream};

mod Local;

#[cfg(test)]
mod Test;

/// Compile the shared lexicon from its definition file.
fn Global_Table() -> Result<LexiconCore::Table::Table, String> {
	LexiconCore::Compile::Fn(include_str!("../../Source/Definition.rs"))
}

fn Compile_Error(Why:String) -> TokenStream {
	let Literal = Pm_Literal::string(&Why);

	quote! { compile_error!(#Literal) }.into()
}

/// Expand one lexeme call or pipe through the shared lexicon.
#[proc_macro]
pub fn T(Input:TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	match Global_Table()
		.and_then(|Table| Table.Expand(&From_Stream(Stream)))
	{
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
