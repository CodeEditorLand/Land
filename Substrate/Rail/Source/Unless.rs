//! # Rail::Unless: the `unless` attribute body
//!
//! ## Contract
//!
//! - `Fn(<Attr>, <Item>) -> TokenStream` MUST wrap an item in
//!   `#[cfg(not(<flag>))]` for the named capability.
//!
//! ## Limits
//!
//! - A non-literal path or bad capability path is refused at the call site.

/// Wrap an item in `#[cfg(not(<flag>))]` for the named capability.
pub(crate) fn Fn(Attr: TokenStream, Item: TokenStream) -> TokenStream {

	let Path = Compositional::Recover! {
		Result: syn::parse::<LitStr>(Attr),

		Miss: |Error| return Error.to_compile_error().into()
	};

	let Flag = Compositional::Recover! {
		Result: Flag_From_Path(&Path.value())
			.map_err(At_Call_Site)
			.map(|Ability| Ident::new(&Ability.Flag, Path.span())),

		Miss: |Error| return Error.to_compile_error().into()
	};

	let Item: TokenStream2 = Item.into();

	quote! {
		#[cfg(not(#Flag))]
		#Item
	}
	.into()
}

use proc_macro::TokenStream;

use proc_macro2::{Ident, TokenStream as TokenStream2};

use quote::quote;

use syn::LitStr;

use crate::{
	At_Call_Site::Fn as At_Call_Site,
	Flag_From_Path::Fn as Flag_From_Path,
};
