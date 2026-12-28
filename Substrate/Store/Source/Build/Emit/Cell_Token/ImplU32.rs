//! # LibraryStore::Build::Emit::Cell_Token::ImplU32: the cell token for u32

impl Trait for u32 {

	fn Cell_Token(&self) -> TokenStream {
		let Literal = proc_macro2::Literal::u32_unsuffixed(*self);

		quote! { #Literal }
	}
}

use proc_macro2::TokenStream;

use quote::quote;

use super::Trait;
