//! # LibraryStore::Build::Emit::Composition_Crate: the generated `Composition` crate: the single build input whose `CFG` const is the pure function of the selected composition and the capabilities it provides

/// The generated `Composition` crate: the single build input whose `CFG` const
/// is the pure function of the selected composition and the capabilities it
/// provides.
pub fn Fn(
	Active: &crate::Contract::Composition::Type,

	Capabilities: &[crate::Contract::Capability::Type],
) -> Result<String, String> {
	let List = format!("{}|{}", Active.ID, Active.Capabilities.join(","));

	let Digest = Projective::File::Digest_Of::Fn(&List);

	let ID = &Active.ID;

	let Caps: Vec<TokenStream> =
		Active.Capabilities.iter().map(|Each| quote! { #Each }).collect();

	let Flags: Vec<TokenStream> = Capabilities
		.iter()
		.filter(|Each| {
			Each.Compiled
				&& !Each.Feature.is_empty()
				&& crate::Contract::Composition::Provides_Capability::Fn(
					Active, Each,
				)
		})
		.map(|Each| {
			let Flag = Compositional::Cfg::Capability::Capability_Name::Fn(
				&Each.Feature,
			);

			quote! { #Flag }
		})
		.collect();

	Render::Fn(quote! {
		pub const DIGEST:&str = #Digest;

		pub const ACTIVE:&str = #ID;

		pub const CAPABILITIES:&[&str] = &[ #(#Caps),* ];

		pub const CFG:&[&str] = &[ #(#Flags),* ];

		pub fn Has(Capability:&str) -> bool {
			Capability.is_empty() || CAPABILITIES.iter().any(|Each| *Each == Capability)
		}
	})
}

use super::*;
