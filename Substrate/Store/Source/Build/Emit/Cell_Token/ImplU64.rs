//! # LibraryStore::Build::Emit::Cell_Token::ImplU64: the cell token for u64

impl EmitCell_Token for u64 {

	fn Cell_Token(&self) -> TokenStream {
		let Literal = proc_macro2::Literal::u64_unsuffixed(*self);

		quote! { #Literal }
	}

	fn Cell_Type(&self) -> &'static str { "u64" }

	fn Cell_Default(&self) -> &'static str { "0" }
}

use proc_macro2::TokenStream;

use quote::quote;

use super::EmitCell_Token;
