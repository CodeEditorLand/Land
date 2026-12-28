//! # LibraryStore::Build::Emit::Cell_Token::ImplUsize: the cell token for usize

impl Trait for usize {

	fn Cell_Token(&self) -> TokenStream {
		let Literal = proc_macro2::Literal::usize_unsuffixed(*self);

		quote! { #Literal }
	}
}

use proc_macro2::TokenStream;

use quote::quote;

use super::Trait;
