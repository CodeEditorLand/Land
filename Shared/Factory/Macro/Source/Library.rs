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

use proc_macro2::TokenStream as Stream;

use quote::quote;

use Lexicon::Piece::{From_Stream, To_Stream};

mod Compile;

mod Define;

mod Local;

#[cfg(test)]
mod Test;

/// Expand one lexeme call or pipe through the shared lexicon.
#[proc_macro]
pub fn T(Input:TokenStream) -> TokenStream {

	let Stream = Stream::from(Input);

	match Compile::Global_Table().and_then(|Table| Table.Expand(&From_Stream(Stream))) {
		Ok(Output) => To_Stream(&Output).into(),

		Err(Why) => Compile::Error(Why),
	}
}

/// Expand one local lexeme call `Local!(V, Name(...))`.
#[proc_macro]
pub fn Local(Input:TokenStream) -> TokenStream { Local::Fn(Input) }

/// Emit the shared lexicon's reference table (derived from the table).
#[proc_macro]
pub fn reference(_Input:TokenStream) -> TokenStream {

	match Compile::Global_Table() {
		Ok(Table) => {
			let Literal = proc_macro2::Literal::string(&Table.Reference());

			quote! { pub const Reference:&str = #Literal; }.into()
		},

		Err(Why) => Compile::Error(Why),
	}
}

/// Compile a local `L! { local V ... }` block into a forwarding wrapper.
#[proc_macro]
pub fn L(Input:TokenStream) -> TokenStream {

	let Stream = Stream::from(Input);

	match Define::Fn(&From_Stream(Stream)) {
		Ok(Output) => Output.into(),

		Err(Why) => Compile::Error(Why),
	}
}
