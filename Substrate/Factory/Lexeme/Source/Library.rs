//! # Lexeme: the in-memory proc-macro face of Factory
//!
//! ## Contract
//!
//! - `T!` MUST expand the shared lexicon through Factory/Lexical; `Local!` MUST
//!   expand a crate's local `L!` block through the same engine; `L!` MUST emit
//!   the forwarding `macro_rules! V` wrapper; `reference!` MUST derive how-to
//!   from the compiled table.
//! - An unknown shape/atom, wrong arity, malformed pipe, local lexicon without
//!   matching `L!` block, or non-local `L!` block MUST be refused.
//!
//! ## Limits
//!
//! - rust-analyzer expands proc macros in memory; template tokens carry
//!   call-site span.
//! - The shared lexicon lives in Factory::Definition.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

mod Compile;

mod Define;

mod Error;

mod Local;

#[cfg(test)]
mod Test;

/// Expand one lexeme call or pipe through the shared lexicon.
#[proc_macro]
pub fn T(Input: TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	match Compile::Fn::Fn()
		.and_then(|Table| Expand_Table(&Table, &From_Stream(Stream)))
	{
		Ok(Output) => To_Stream(&Output).into(),

		Err(Why) => Error::Fn(Why),
	}
}

/// Expand one local lexeme call `Local!(V, Name(...))`.
#[proc_macro]
pub fn Local(Input: TokenStream) -> TokenStream { Local::Entry::Fn(Input) }

/// Emit the shared lexicon's reference table (derived from the table).
#[proc_macro]
pub fn reference(_Input: TokenStream) -> TokenStream {
	match Compile::Fn::Fn() {
		Ok(Table) => {
			let Literal =
				proc_macro2::Literal::string(&Reference_Table(&Table));

			quote! { pub const Reference:&str = #Literal; }.into()
		},

		Err(Why) => Error::Fn(Why),
	}
}

/// Compile a local `L! { local V ... }` block into a forwarding wrapper.
#[proc_macro]
pub fn L(Input: TokenStream) -> TokenStream {
	match Define::Fn(&From_Stream(Stream::from(Input))) {
		Ok(Output) => Output.into(),

		Err(Why) => Error::Fn(Why),
	}
}

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Stream;
use quote::quote;
use Lexical::{
	Lexeme::Piece::Convert::{
		From_Stream::Fn as From_Stream,
		To_Stream::Fn as To_Stream,
	},
	Pipeline::Table::{
		Expand::Fn as Expand_Table,
		Reference::Fn as Reference_Table,
	},
};
