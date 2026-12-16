//! # Hole: build a `#Name` interpolation
//!
//! ## What this is
//!
//! Turns a parameter name into the `#Name` token pair a `quote!` template
//! interpolates. The hole carries call-site span so a fold error names the
//! declaration it came from.
//!
//! ## Why it exists
//!
//! A template stores `#Param` literally; the folder needs to build the same
//! hole for a pipe's accumulated input and for a shape parameter. One builder
//! keeps the punctuation and span identical in both places.
//!
//! ## What it refuses
//!
//! Nothing: a hole is syntax, not a judgment.

use proc_macro2::{Punct, Spacing, Span, TokenStream as Stream};
use quote::quote;
use syn::Ident as SynIdent;

/// Build `# Ident` so the generated `quote_spanned!` interpolates the local.
pub(crate) fn Fn(Name:&SynIdent) -> Stream {
	let mut Hash = Punct::new('#', Spacing::Alone);

	Hash.set_span(Span::call_site());

	quote! { #Hash #Name }
}
