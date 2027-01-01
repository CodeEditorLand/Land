//! # Rail::Nested_Attribute: read a nested `Rail::when`/`unless` attribute
//!
//! ## Contract
//!
//! - `Fn(&TokenStream) -> Result<Option<Guard>, String>` MUST read a nested
//!   `#[Rail::when("...")]` or `#[Rail::unless("...")]` attribute body into its
//!   `Guard` descriptor, if that is what the bracket group holds.
//! - A non-literal path, a path without `Capability/`, or a raw `land_cap_*`
//!   flag MUST be refused.
//!
//! ## Limits
//!
//! - Recognises the `Rail` attribute only; the retired `Connective` facade
//!   alias is no longer recognised.

/// Read a nested `#[Rail::when("...")]` attribute body into its `Guard`.
pub(crate) fn Fn(
	Stream: &TokenStream2,
) -> Result<Option<super::Descriptor::Guard>, String> {

	let Tokens: Vec<TokenTree> = Stream.clone().into_iter().collect();

	let Some(TokenTree::Ident(Crate)) = Tokens.first() else {
		return Ok(None);
	};

	if Crate != "Rail" {
		return Ok(None);
	}

	if Tokens.len() != 5 {
		return Ok(None);
	}

	if !Is_Punct(&Tokens[1], ':') || !Is_Punct(&Tokens[2], ':') {
		return Ok(None);
	}

	let TokenTree::Ident(Name) = &Tokens[3] else {
		return Ok(None);
	};

	let Negate = match Name.to_string().as_str() {
		"when" => false,

		"unless" => true,

		_ => return Ok(None),
	};

	let TokenTree::Group(Arguments) = &Tokens[4] else {
		return Err(String::from(
			"`when`/`unless` expects a `Capability/<Name>` literal",
		));
	};

	if Arguments.delimiter() != Delimiter::Parenthesis {
		return Err(String::from(
			"`when`/`unless` expects a `Capability/<Name>` literal",
		));
	}

	let Path = syn::parse2::<LitStr>(Arguments.stream())
		.map_err(|Error| Error.to_string())?;

	Ok(Some(super::Descriptor::Guard {
		Ability: Flag_From_Path(&Path.value())?,
		Negate,
	}))
}

use proc_macro2::{Delimiter, TokenStream as TokenStream2, TokenTree};

use syn::LitStr;

use crate::{Flag_From_Path::Fn as Flag_From_Path, Is_Punct::Fn as Is_Punct};
