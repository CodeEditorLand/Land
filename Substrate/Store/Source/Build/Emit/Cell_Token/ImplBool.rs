//! # LibraryStore::Build::Emit::Cell_Token::ImplBool: the cell token for bool

impl Trait for bool {
	fn Cell_Token(&self) -> TokenStream {
		quote! { #self }
	}

	fn Cell_Type(&self) -> &'static str {
		"bool"
	}

	fn Cell_Default(&self) -> &'static str {
		"false"
	}
}

use proc_macro2::TokenStream;
use quote::quote;

use super::Trait;
