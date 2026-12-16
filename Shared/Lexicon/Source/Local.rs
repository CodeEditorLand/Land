//! # Local: emit a crate's own local-lexeme macro
//!
//! ## What this is
//!
//! The local `L!` form now emits a forwarding `macro_rules! V` wrapper: every
//! `V!(...)` call is forwarded to the generic `FactoryMacro::Local!` proc
//! macro, which expands the local shapes with call-site spans.
//!
//! ## Why it exists
//!
//! `macro_rules!` template tokens carry definition-site spans and never emit
//! the arm's shape name, so local lexeme names cannot be mapped by
//! rust-analyzer. Forwarding to a proc macro keeps the macro name automatic
//! (`local V` → `V!`) while allowing call-site span stamping.
//!
//! ## What it refuses
//!
//! - A local block whose fold fails is still refused at the shape name span.

use proc_macro2::{Punct, Spacing, Span, TokenStream as Stream, TokenStream};
use quote::quote;
use syn::Ident as SynIdent;

use crate::Declaration::Declaration;

/// Emit a forwarding `macro_rules!` wrapper for the declared local shapes.
pub(crate) fn Fn(Entry:Vec<Declaration>, Name:Option<SynIdent>) -> TokenStream {
	let _ = Entry;

	let Macro_Name =
		Name.unwrap_or_else(|| SynIdent::new("T", Span::call_site()));

	let Tokens = SynIdent::new("Tokens", Span::call_site());

	let Dollar = Punct::new('$', Spacing::Alone);

	quote! {
		#[allow(unused_macros)]
		macro_rules! #Macro_Name {
			( #Dollar ( #Dollar #Tokens : tt ) * ) => {
				::FactoryMacro::Local!( #Macro_Name , #Dollar ( #Dollar #Tokens ) * )
			};
		}
	}
	.into()
}
