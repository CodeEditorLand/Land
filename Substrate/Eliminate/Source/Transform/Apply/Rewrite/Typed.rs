//! # Eliminate::Transform::Apply::Rewrite::Typed: wrap a replacement in a typed block

/// Wrap a replacement in a typed block `{ let Eliminated: T = <init>;
/// Eliminated }` so the binding's annotation still selects generic inference
/// at the use site.
pub(super) fn Fn(Replacement: &Expr, Type: &syn::Type) -> Expr {
	let Identifier =
		syn::Ident::new("Eliminated", proc_macro2::Span::call_site());

	syn::parse2(quote!({
		let #Identifier: #Type = #Replacement;

		#Identifier
	}))
	.expect("typed block")
}

use quote::quote;
use syn::Expr;
