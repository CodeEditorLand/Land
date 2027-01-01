//! # Lexeme::Local::Request: the parsed `Name, Body` call
//!
//! ## Contract
//!
//! - `LocalRequestRow`: the macro name and the token body parsed from one local
//!   lexeme call.

pub mod ImplParse;

pub(super) struct LocalRequestRow {
	pub(super) Name: SynIdent,

	pub(super) Body: Stream,
}

use proc_macro2::TokenStream as Stream;
use syn::Ident as SynIdent;
