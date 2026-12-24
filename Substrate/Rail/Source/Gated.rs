//! # Rail::Gated: the `gated` attribute body
//!
//! ## Contract
//!
//! - `Fn(<Item>) -> TokenStream` MUST rewrite nested `when`/`unless` attributes
//!   inside an item into `#[cfg(...)]`.
//!
//! ## Limits
//!
//! - A nested refusal becomes a call-site compile error.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;

use crate::At_Call_Site::Fn as At_Call_Site;

use crate::Rewrite::Fn as Rewrite;

/// Rewrite nested `when`/`unless` attributes inside an item into `#[cfg(...)]`.
pub(crate) fn Fn(Item:TokenStream) -> TokenStream {
	let Item:TokenStream2 = Item.into();

	match Rewrite(Item) {
		Ok(Out) => Out.into(),

		Err(Why) => At_Call_Site(Why).to_compile_error().into(),
	}
}
