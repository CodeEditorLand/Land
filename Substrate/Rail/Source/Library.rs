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
//! - Every capability attribute is modeled as a `Descriptor::Guard` over a
//!   `Descriptor::Ability` (name + derived `land_cap_*` flag); the retired
//!   `Connective` attribute alias is not recognised.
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

mod At_Call_Site;

mod Descriptor;

mod Flag_From_Path;

mod Gated;

mod Is_Punct;

mod Nested_Attribute;

mod Rewrite;

mod Unless;

mod When;

#[cfg(test)]
mod Tests;

/// Wrap an item in `#[cfg(<flag>)]` for the named capability.
#[proc_macro_attribute]
pub fn when(Attr: TokenStream, Item: TokenStream) -> TokenStream {
	When::Fn(Attr, Item)
}

/// Wrap an item in `#[cfg(not(<flag>))]` for the named capability.
#[proc_macro_attribute]
pub fn unless(Attr: TokenStream, Item: TokenStream) -> TokenStream {
	Unless::Fn(Attr, Item)
}

/// Rewrite nested `when`/`unless` attributes inside an item into `#[cfg(...)]`.
#[proc_macro_attribute]
pub fn gated(_Attr: TokenStream, Item: TokenStream) -> TokenStream {
	Gated::Fn(Item)
}

use proc_macro::TokenStream;
