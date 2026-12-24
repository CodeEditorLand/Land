//! # LibraryStore::Build::Emit::Terminal_Registry

use super::*;

/// Render the terminal-state registry from `LibraryStore::Lifecycle::Terminal` rows.
pub fn Fn(
	Rows:&[crate::Lifecycle::Terminal::Type],
) -> Result<String, String> {
	use quote::quote;

	let Entries = Rows.iter().map(|Each| {
		let (ID, Owner, Kind, Trigger, Code, Gate) = (
			&Each.ID,
			&Each.Owner,
			&Each.Kind,
			&Each.Trigger,
			&Each.Code,
			&Each.Gate,
		);

		let Cleanup = Each.Cleanup.iter().map(|Step| quote!(#Step));

		quote!((#ID, #Owner, #Kind, #Trigger, #Code, &[#(#Cleanup),*], #Gate))
	});

	let Tokens = quote! {
		pub const TERMINALS:&[(&str, &str, &str, &str, &str, &[&str], &str)] = &[#(#Entries),*];

		pub fn Terminal(ID:&str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static str)> {
			TERMINALS.iter().find(|Each| Each.0 == ID)
		}
	};

	Render_Header::Fn(Tokens, &Header_Asset::Fn(Terminal_Header_Text::Const))
}
