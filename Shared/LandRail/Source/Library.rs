//! # LandRail: static cfg sugar over a rail flag
//!
//! ## What this is
//!
//! `#[LandRail::when("land_cap_command_relay")]` expands an item to
//! `#[cfg(land_cap_command_relay)] <item>`.
//!
//! ## Why it exists
//!
//! The macro does **not** read state: it is static syntax sugar over the cfg
//! flag the build script emits from the rails. One reader (build.rs) keeps
//! cargo's tracking honest; the attribute names the stop in code.
//!
//! ## What it refuses
//!
//! - A non-literal flag name: refused at the call site.

use proc_macro::TokenStream;

use quote::quote;

use syn::{LitStr, parse_macro_input};

/// Wrap an item in `#[cfg(<flag>)]`.
#[proc_macro_attribute]
pub fn when(Attr:TokenStream, Item:TokenStream) -> TokenStream {

	let Flag = parse_macro_input!(Attr as LitStr);

	let Item:proc_macro2::TokenStream = Item.into();

	quote! {
		#[cfg(#Flag)]
		#Item
	}
	.into()
}
