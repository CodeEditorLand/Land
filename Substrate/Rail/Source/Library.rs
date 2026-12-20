//! # Rail: capability-gated items over the Connective cfg flags
//!
//! ## Contract
//!
//! - `#[Rail::when("Capability/<Name>")]` MUST expand to
//!   `#[cfg(land_cap_<name>)] <item>`.
//! - `#[Rail::unless("Capability/<Name>")]` MUST expand to
//!   `#[cfg(not(land_cap_<name>))] <item>`.
//! - `#[Rail::gated]` MUST rewrite nested `when`/`unless` attributes on the
//!   enclosing item.
//! - A non-literal path, a path without `Capability/`, or a raw `land_cap_*`
//!   flag MUST be refused at the call site.
//!
//! ## Limits
//!
//! - Static syntax sugar only; it does not read state or emit flags.
//! - The build script owns flag emission; the attribute only names the
//!   capability.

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

use proc_macro::TokenStream;
use proc_macro2::{
	Delimiter,
	Group,
	Ident,
	Span,
	TokenStream as TokenStream2,
	TokenTree,
};
use quote::quote;
use syn::LitStr;

/// Derive the cfg flag from a `Capability/<Name>` path.
fn Flag_From_Path(Path:&str) -> Result<String, syn::Error> {
	if Path.starts_with("land_cap_") {
		return Err(syn::Error::new(
			Span::call_site(),
			"raw `land_cap_*` flag refused; name a `Capability/<Name>` path \
			 instead",
		));
	}

	let Name = Path.strip_prefix("Capability/").ok_or_else(|| {
		syn::Error::new(
			Span::call_site(),
			"expected a `Capability/<Name>` path",
		)
	})?;

	if Name.is_empty() {
		return Err(syn::Error::new(
			Span::call_site(),
			"capability path has no name",
		));
	}

	Ok(Compositional::Cfg::Capability_Flag(Name))
}

/// Wrap an item in `#[cfg(<flag>)]` for the named capability.
#[proc_macro_attribute]
pub fn when(Attr:TokenStream, Item:TokenStream) -> TokenStream {
	let Path = Compositional::Recover! {
		Result: syn::parse::<LitStr>(Attr),

		Miss: |Error| return Error.to_compile_error().into()
	};

	let Flag = Compositional::Recover! {
		Result: Flag_From_Path(&Path.value())
			.map(|Flag| Ident::new(&Flag, Path.span())),

		Miss: |Error| return Error.to_compile_error().into()
	};

	let Item:TokenStream2 = Item.into();

	quote! {
		#[cfg(#Flag)]
		#Item
	}
	.into()
}

/// Wrap an item in `#[cfg(not(<flag>))]` for the named capability.
#[proc_macro_attribute]
pub fn unless(Attr:TokenStream, Item:TokenStream) -> TokenStream {
	let Path = Compositional::Recover! {
		Result: syn::parse::<LitStr>(Attr),

		Miss: |Error| return Error.to_compile_error().into()
	};

	let Flag = Compositional::Recover! {
		Result: Flag_From_Path(&Path.value())
			.map(|Flag| Ident::new(&Flag, Path.span())),

		Miss: |Error| return Error.to_compile_error().into()
	};

	let Item:TokenStream2 = Item.into();

	quote! {
		#[cfg(not(#Flag))]
		#Item
	}
	.into()
}

/// Whether a token is the given punctuation character.
fn Is_Punct(Token:&TokenTree, Character:char) -> bool {
	matches!(Token, TokenTree::Punct(Punctuation) if Punctuation.as_char() == Character)
}

/// Read a nested `#[Rail::when("...")]` attribute body, if that is what
/// the bracket group holds.
fn Nested_Attribute(
	Stream:&TokenStream2,
) -> Result<Option<(bool, String)>, syn::Error> {
	let Tokens:Vec<TokenTree> = Stream.clone().into_iter().collect();

	let Some(TokenTree::Ident(Crate)) = Tokens.first() else {
		return Ok(None);
	};

	if Crate != "Rail" && Crate != "Connective" {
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
		return Err(syn::Error::new(
			Span::call_site(),
			"`when`/`unless` expects a `Capability/<Name>` literal",
		));
	};

	if Arguments.delimiter() != Delimiter::Parenthesis {
		return Err(syn::Error::new(
			Span::call_site(),
			"`when`/`unless` expects a `Capability/<Name>` literal",
		));
	}

	let Path = syn::parse2::<LitStr>(Arguments.stream())?;

	let Flag = Flag_From_Path(&Path.value())?;

	Ok(Some((Negate, Flag)))
}

/// Rewrite every nested `#[Rail::when(...)]` / `#[Rail::unless(...)]`
/// attribute in a token stream into the `#[cfg(...)]` attribute it denotes.
fn Rewrite(Stream:TokenStream2) -> Result<TokenStream2, syn::Error> {
	let Tokens:Vec<TokenTree> = Stream.into_iter().collect();

	let mut Out = Vec::with_capacity(Tokens.len());

	let mut Index = 0;

	while Index < Tokens.len() {
		if Is_Punct(&Tokens[Index], '#') {
			if let Some(TokenTree::Group(Group_Token)) = Tokens.get(Index + 1) {
				if Group_Token.delimiter() == Delimiter::Bracket {
					if let Some((Negate, Flag)) =
						Nested_Attribute(&Group_Token.stream())?
					{
						let Flag = Ident::new(&Flag, Span::call_site());

						let Replacement = if Negate {
							quote! { #[cfg(not(#Flag))] }
						} else {
							quote! { #[cfg(#Flag)] }
						};

						Out.extend(Replacement);

						Index += 2;

						continue;
					}
				}
			}
		}

		match &Tokens[Index] {
			TokenTree::Group(Group_Token) => {
				let New = Rewrite(Group_Token.stream())?;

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

/// Rewrite nested `when`/`unless` attributes inside an item into `#[cfg(...)]`.
#[proc_macro_attribute]
pub fn gated(_Attr:TokenStream, Item:TokenStream) -> TokenStream {
	let Item:TokenStream2 = Item.into();

	match Rewrite(Item) {
		Ok(Out) => Out.into(),

		Err(Error) => Error.to_compile_error().into(),
	}
}
