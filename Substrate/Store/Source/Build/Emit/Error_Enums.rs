//! # LibraryStore::Build::Emit::Error_Enums: the error enums per boundary as generated Rust: one `pub enum <Boundary>` per boundary in the Error table, with `Code` and `ID` accessors

/// The error enums per boundary as generated Rust: one `pub enum <Boundary>`
/// per boundary in the Error table, with `Code` and `ID` accessors.
pub fn Fn(Rows: &[crate::Foundation::Error::Type]) -> Result<String, String> {
	let mut By_Boundary: BBTreeMap<
		String,
		Vec<&crate::Foundation::Error::Type>,
	> = BBTreeMap::new();

	for Each in Rows {
		By_Boundary.entry(Each.Boundary.clone()).or_default().push(Each);
	}

	let mut Items: Vec<TokenStream> = Vec::new();

	for (Boundary, Rows) in &By_Boundary {
		let Enum = Ident::new(Boundary, Span::call_site());

		let mut Variants: Vec<Ident> = Vec::new();

		let mut Codes: Vec<TokenStream> = Vec::new();

		let mut IDs: Vec<TokenStream> = Vec::new();

		for Each in Rows {
			let Variant = Ident::new(
				Each.ID
					.split_once('.')
					.map(|(_, Right)| Right)
					.unwrap_or(&Each.ID),
				Span::call_site(),
			);

			let Code = &Each.Code;

			let ID = &Each.ID;

			Codes.push(quote! { Self::#Variant => #Code });

			IDs.push(quote! { Self::#Variant => #ID });

			Variants.push(Variant);
		}

		Items.push(quote! {
			pub enum #Enum {
				#(#Variants),*
			}

			impl #Enum {
				pub fn Code(self) -> &'static str {
					match self {
						#(#Codes),*
					}
				}

				pub fn ID(self) -> &'static str {
					match self {
						#(#IDs),*
					}
				}
			}
		});
	}

	Render::Fn(quote! { #(#Items)* })
}

use super::*;
