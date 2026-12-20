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

/// Convert a refusal message into a call-site compile error.
fn At_Call_Site(Message:String) -> syn::Error {
	syn::Error::new(Span::call_site(), Message)
}

/// Derive the cfg flag from a `Capability/<Name>` path.
fn Flag_From_Path(Path:&str) -> Result<String, String> {
	if Path.starts_with("land_cap_") {
		return Err(String::from(
			"raw `land_cap_*` flag refused; name a `Capability/<Name>` path \
			 instead",
		));
	}

	let Name = Path
		.strip_prefix("Capability/")
		.ok_or_else(|| String::from("expected a `Capability/<Name>` path"))?;

	if Name.is_empty() {
		return Err(String::from("capability path has no name"));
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
			.map_err(At_Call_Site)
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
			.map_err(At_Call_Site)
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
) -> Result<Option<(bool, String)>, String> {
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

	let Flag = Flag_From_Path(&Path.value())?;

	Ok(Some((Negate, Flag)))
}

/// Rewrite every nested `#[Rail::when(...)]` / `#[Rail::unless(...)]`
/// attribute in a token stream into the `#[cfg(...)]` attribute it denotes.
fn Rewrite(Stream:TokenStream2) -> Result<TokenStream2, String> {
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

		Err(Why) => At_Call_Site(Why).to_compile_error().into(),
	}
}

#[cfg(test)]
mod Tests {
	use proc_macro2::TokenStream as TokenStream2;

	use super::{Flag_From_Path, Nested_Attribute, Rewrite};

	#[test]
	fn flag_from_path_accepts_capability_path() {
		assert_eq!(
			Flag_From_Path("Capability/Window"),
			Ok(String::from("land_cap_window"))
		);

		assert_eq!(
			Flag_From_Path("Capability/CommandRelay"),
			Ok(String::from("land_cap_command_relay"))
		);
	}

	#[test]
	fn flag_from_path_refuses_bad_paths() {
		assert!(
			Flag_From_Path("land_cap_window")
				.expect_err("a raw flag is refused")
				.contains("raw `land_cap_*` flag refused")
		);

		assert_eq!(
			Flag_From_Path("Window"),
			Err(String::from("expected a `Capability/<Name>` path"))
		);

		assert_eq!(
			Flag_From_Path("Capability/"),
			Err(String::from("capability path has no name"))
		);
	}

	#[test]
	fn nested_attribute_reads_when_and_unless() {
		let When:TokenStream2 =
			quote::quote! { Rail::when("Capability/Window") };

		assert_eq!(
			Nested_Attribute(&When),
			Ok(Some((false, String::from("land_cap_window"))))
		);

		let Unless:TokenStream2 =
			quote::quote! { Connective::unless("Capability/Window") };

		assert_eq!(
			Nested_Attribute(&Unless),
			Ok(Some((true, String::from("land_cap_window"))))
		);

		let Other:TokenStream2 =
			quote::quote! { serde::thing("Capability/Window") };

		assert_eq!(Nested_Attribute(&Other), Ok(None));
	}

	#[test]
	fn nested_attribute_refuses_non_literal_and_raw_flag() {
		let NonLiteral:TokenStream2 = quote::quote! { Rail::when(Window) };

		assert!(
			Nested_Attribute(&NonLiteral)
				.expect_err("a non-literal path is refused")
				.contains("expects a `Capability/<Name>` literal")
		);

		let RawFlag:TokenStream2 =
			quote::quote! { Rail::when("land_cap_window") };

		assert!(
			Nested_Attribute(&RawFlag)
				.expect_err("a raw flag is refused")
				.contains("raw `land_cap_*` flag refused")
		);

		let BadPath:TokenStream2 = quote::quote! { Rail::when("Window") };

		assert_eq!(
			Nested_Attribute(&BadPath),
			Err(String::from("expected a `Capability/<Name>` path"))
		);
	}

	#[test]
	fn rewrite_replaces_nested_attributes_and_keeps_others() {
		let Input:TokenStream2 = quote::quote! {
			#[Rail::when("Capability/Window")]
			#[serde(rename = "x")]
			fn Sample() {}
		};

		let Out = Rewrite(Input).expect("rewrite succeeds");

		let Text = Out.to_string();

		assert!(Text.contains("# [cfg (land_cap_window)]"), "{Text}");

		assert!(Text.contains("# [serde (rename = \"x\")]"), "{Text}");

		assert!(!Text.contains("Rail :: when"), "{Text}");
	}

	#[test]
	fn rewrite_propagates_nested_refusals() {
		let Input:TokenStream2 = quote::quote! {
			#[Rail::unless("land_cap_window")]
			fn Sample() {}
		};

		let Why = Rewrite(Input).expect_err("a raw nested flag is refused");

		assert!(Why.contains("raw `land_cap_*` flag refused"), "{Why}");
	}
}
