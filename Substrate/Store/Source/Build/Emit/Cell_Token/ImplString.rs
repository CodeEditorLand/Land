//! # LibraryStore::Build::Emit::Cell_Token::ImplString: the cell token for String

impl EmitCell_Token for String {

	fn Cell_Token(&self) -> TokenStream {
		quote! { #self }
	}

	fn Cell_Type(&self) -> &'static str { "&'static str" }

	fn Cell_Default(&self) -> &'static str { "\"\"" }
}

use proc_macro2::TokenStream;

use quote::quote;

use super::EmitCell_Token;
