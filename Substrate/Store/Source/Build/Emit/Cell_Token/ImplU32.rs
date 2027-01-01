//! # LibraryStore::Build::Emit::Cell_Token::ImplU32: the cell token for u32

impl EmitCell_Token for u32 {

	fn Cell_Token(&self) -> TokenStream {
		let Literal = proc_macro2::Literal::u32_unsuffixed(*self);

		quote! { #Literal }
	}

	fn Cell_Type(&self) -> &'static str { "u32" }

	fn Cell_Default(&self) -> &'static str { "0" }
}

use proc_macro2::TokenStream;

use quote::quote;

use super::EmitCell_Token;
