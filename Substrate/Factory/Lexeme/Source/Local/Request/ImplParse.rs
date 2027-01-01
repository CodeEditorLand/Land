//! # Lexeme::Local::Request::ImplParse: parse `Name, Body`
//!
//! ## Contract
//!
//! - `Parse for Struct`: parses one identifier, a comma and the remaining token
//!   body.

impl Parse for LocalRequestRow {
	fn parse(Input: ParseStream) -> syn::Result<Self> {
		let Name: SynIdent = Input.parse()?;

		Input.parse::<Token![,]>()?;

		Ok(Self {
			Body: {
				let Eliminated: Stream = Input.parse()?;

				Eliminated
			},
			Name,
		})
	}
}

use proc_macro2::TokenStream as Stream;
use syn::{
	Ident as SynIdent,
	Token,
	parse::{Parse, ParseStream},
};

use super::LocalRequestRow;
