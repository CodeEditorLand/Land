//! # LibraryStore::Build::Emit::Route_Registration_For: the route registration list for one composition, rail-gated per compiled capability: `ROUTES_BASE`, one `ROUTES_<Capability>` const each, and `Routes()`

/// The route registration list for one composition, rail-gated per compiled
/// capability: `ROUTES_BASE` plus one `ROUTES_<Capability>` const per compiled
/// capability (empty under `#[Rail::unless(...)]`), and `Routes()` combining
/// them.
pub fn Fn(
	Rails: &[crate::Flow::Rail::Type],

	Rows: &[crate::Contract::Route::Type],

	Capabilities: &[crate::Contract::Capability::Type],
) -> Result<String, String> {
	let mut Base: Vec<TokenStream> = Vec::new();

	let mut Per_Cap: Vec<(String, String, String, Vec<TokenStream>)> =
		Vec::new();

	for Each in Rows {
		let Command = &Each.Command;

		let Handler = &Each.Handler;

		let Capability = &Each.Capability;

		let State = &Each.State;

		let Triple = quote! { (#Command, #Handler, #Capability, #State) };

		if Capability.is_empty() {
			Base.push(Triple);

			continue;
		}

		let Found = Capabilities
			.iter()
			.find(|One| One.ID == *Capability)
			.ok_or_else(|| {
				format!(
					"route `{Command}` names unknown capability `{Capability}`"
				)
			})?;

		S!(Guard(
			Found.Compiled && !Found.Feature.is_empty(),
			format!(
				"route `{Command}` depends on capability `{Capability}`, \
				 which is not compiled"
			)
		));

		let Name: String = Capability
			.chars()
			.map(|Each| if Each.is_alphanumeric() { Each } else { '_' })
			.collect();

		match Per_Cap.iter_mut().find(|(Feature, ..)| *Feature == Found.Feature)
		{
			Some((_, _, _, Triples)) => Triples.push(Triple),

			None => {
				Per_Cap.push((
					Found.Feature.clone(),
					Found.ID.clone(),
					Name,
					vec![Triple],
				))
			},
		}
	}

	let List = Rows
		.iter()
		.map(|Each| {
			// The route rail is the one reduced source: `Route/<command>` On
			// iff the active composition provides the route's capability.
			let ID = format!("Route/{}", Each.Command);

			format!(
				"{}|{}|{}|{}",
				Each.Command,
				Each.Handler,
				Each.Capability,
				Rails.iter().any(|One| One.ID == ID && One.State == "On")
			)
		})
		.collect::<Vec<_>>()
		.join("\n");

	let Digest = Projective::File::Digest_Of::Fn(&List);

	let mut Items: Vec<TokenStream> = Vec::new();

	Items.push(quote! {
		pub const ROUTES_BASE:&[(&str, &str, &str, &str)] = &[ #(#Base),* ];
	});

	let mut Names: Vec<Ident> = Vec::new();

	for (_Feature, ID, Name, Triples) in &Per_Cap {
		let Const = Ident::new(&format!("ROUTES_{Name}"), Span::call_site());

		let Path = format!("Capability/{ID}");

		Items.push(quote! {
			#[Rail::when(#Path)]
			pub const #Const:&[(&str, &str, &str, &str)] = &[ #(#Triples),* ];

			#[Rail::unless(#Path)]
			pub const #Const:&[(&str, &str, &str, &str)] = &[];
		});

		Names.push(Const);
	}

	Items.push(quote! {
		pub fn Routes() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
			let mut Out:Vec<(&'static str, &'static str, &'static str, &'static str)> = ROUTES_BASE.to_vec();

			#( Out.extend_from_slice(#Names); )*

			Out
		}
	});

	Render_Header::Fn(
		quote! {
			pub const ROUTE_DIGEST:&str = #Digest;

			#(#Items)*
		},
		&Header_Asset::Fn(Route_Header_Text::Const),
	)
}

use super::*;
