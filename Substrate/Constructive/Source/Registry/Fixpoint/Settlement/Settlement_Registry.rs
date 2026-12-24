//! # Constructive::Registry::Fixpoint::Settlement::Settlement_Registry: the generated receipt

use proc_macro2::TokenStream;

use quote::quote;

/// The settlement receipt as generated Rust: `DIGEST`, `COUNT`, `ALL` of
/// `(File, Rows, Digest)` for every settled registry file.
pub fn Fn(
	Files:&[(String, usize, String)],
) -> Result<String, String> {
	let List = Files
		.iter()
		.map(|(File, Count, Digest)| format!("{File}|{Count}|{Digest}"))
		.collect::<Vec<_>>()
		.join("\n");

	let Digest = Projective::File::Digest_Of::Fn(&List);

	let Count = Files.len();

	let Pairs:Vec<TokenStream> = Files
		.iter()
		.map(|(File, Rows, Each_Digest)| {
			quote! { (#File, #Rows, #Each_Digest) }
		})
		.collect();

	Store::Build::Emit::Render::Fn(quote! {
		pub const DIGEST:&str = #Digest;

		pub const COUNT:usize = #Count;

		pub const ALL:&[(&str, usize, &str)] = &[ #(#Pairs),* ];
	})
}
