//! # LibraryStore::Build::Emit::Cell_Token::ImplString: the cell token for String

impl Trait for String {

	fn Cell_Token(&self) -> TokenStream {
		quote! { #self }
	}
}

use proc_macro2::TokenStream;

use quote::quote;

use super::Trait;
