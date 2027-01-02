//! # LibraryStore::Build::Emit::Port: the lifecycle port and its generated machine as Rust tokens: the port id, the lifecycle id, the hooks const and the transition table

/// The lifecycle port and its generated machine as Rust tokens: the port id,
/// the lifecycle id, the hooks const and the transition table, rendered by the
/// same `quote!` + `prettyplease` emitter as the route tables. A procedure's
/// logic is emitted from the port and its machine rows - declarative, stored,
/// and hooked into by further transitions.
pub fn Fn(One: &crate::Workflow::Port::Type) -> Result<String, String> {
	let ID = &One.ID;

	let Lifecycle = &One.Lifecycle;

	let Hooks: Vec<proc_macro2::TokenStream> =
		One.Hooks.iter().map(|Each| quote! { #Each }).collect();

	let Transition: Vec<proc_macro2::TokenStream> =
		crate::Workflow::Port::Lifecycle::Fn(One)
			.iter()
			.map(|Each| {
				let (From, Event, To, Guard) =
					(&Each.From, &Each.Event, &Each.To, &Each.Guard);

				quote! { (#From, #Event, #To, #Guard) }
			})
			.collect();

	use quote::quote;

	Render::Fn(quote! {
		pub const PORT:&str = #ID;

		pub const LIFECYCLE:&str = #Lifecycle;

		pub const HOOKS:&[&str] = &[ #(#Hooks),* ];

		pub const TRANSITION:&[(&str, &str, &str, &str)] = &[ #(#Transition),* ];
	})
}

use super::*;
