//! # LibraryStore::Build::Emit::Cell_Token::ImplUsize: the cell token for usize

impl EmitCell_Token for usize {

	fn Cell_Token(&self) -> TokenStream {
		let Literal = proc_macro2::Literal::usize_unsuffixed(*self);

		quote! { #Literal }
	}

	fn Cell_Type(&self) -> &'static str { "usize" }

	fn Cell_Default(&self) -> &'static str { "0" }
}

use proc_macro2::TokenStream;

use quote::quote;

use super::EmitCell_Token;
