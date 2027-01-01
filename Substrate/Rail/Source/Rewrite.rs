//! # Rail::Rewrite: rewrite nested `when`/`unless` attributes into `#[cfg]`
//!
//! ## Contract
//!
//! - `Fn(<Stream>) -> Result<TokenStream, String>` MUST rewrite every nested
//!   `#[Rail::when(...)]` / `#[Rail::unless(...)]` attribute in a token stream
//!   into the `#[cfg(...)]` attribute its `Guard` denotes.
//!
//! ## Limits
//!
//! - Recurses into groups; other attributes are copied unchanged.

/// Rewrite every nested `#[Rail::when(...)]` / `#[Rail::unless(...)]`
/// attribute in a token stream into the `#[cfg(...)]` attribute it denotes.
pub(crate) fn Fn(Stream: TokenStream2) -> Result<TokenStream2, String> {

	let Tokens: Vec<TokenTree> = Stream.into_iter().collect();

	let mut Out = Vec::with_capacity(Tokens.len());

	let mut Index = 0;

	while Index < Tokens.len() {
		if Is_Punct(&Tokens[Index], '#') {
			if let Some(TokenTree::Group(Group_Token)) = Tokens.get(Index + 1) {
				if Group_Token.delimiter() == Delimiter::Bracket {
					if let Some(Guard) =
						Nested_Attribute(&Group_Token.stream())?
					{
						let Flag =
							Ident::new(&Guard.Ability.Flag, Span::call_site());

						Out.extend(if Guard.Negate {
							quote! { #[cfg(not(#Flag))] }
						} else {
							quote! { #[cfg(#Flag)] }
						});

						Index += 2;

						continue;
					}
				}
			}
		}

		match &Tokens[Index] {
			TokenTree::Group(Group_Token) => {
				let New = Fn(Group_Token.stream())?;

				let mut Replacement = Group::new(Group_Token.delimiter(), New);

				Replacement.set_span(Group_Token.span());

				Out.push(TokenTree::Group(Replacement));
			},

			Other => Out.push(Other.clone()),
		}

		Index += 1;
	}

	Ok(Out.into_iter().collect())
}

use proc_macro2::{
	Delimiter,
	Group,
	Ident,
	Span,
	TokenStream as TokenStream2,
	TokenTree,
};

use quote::quote;

use crate::{
	Is_Punct::Fn as Is_Punct,
	Nested_Attribute::Fn as Nested_Attribute,
};
