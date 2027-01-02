//! # LibraryStore::Build::Emit::Route_Registration: the route registration list as generated Rust: `ROUTE_DIGEST`, `ROUTES` of `(command, handler, capability, state)` derived from authored `Route` rows

/// The route registration list as generated Rust: `ROUTE_DIGEST`, `ROUTES` of
/// `(command, handler, capability, state)` derived from authored
/// `LibraryStore::Contract::Route` rows.
///
/// `State` is carried, not dropped: `Refused` is a decision the consumer must
/// obey, and a record whose decision the reader ignores is decoration.
pub fn Fn(Rows: &[crate::Contract::Route::Type]) -> Result<String, String> {
	let List = Rows
		.iter()
		.map(|Each| {
			format!(
				"{}|{}|{}|{}",
				Each.Command, Each.Handler, Each.Capability, Each.State
			)
		})
		.collect::<Vec<_>>()
		.join("\n");

	let Digest = Projective::File::Digest_Of::Fn(&List);

	let Quadruples: Vec<TokenStream> = Rows
		.iter()
		.map(|Each| {
			let Command = &Each.Command;

			let Handler = &Each.Handler;

			let Capability = &Each.Capability;

			let State = &Each.State;

			quote! { (#Command, #Handler, #Capability, #State) }
		})
		.collect();

	Render_Header::Fn(
		quote! {
			pub const ROUTE_DIGEST:&str = #Digest;

			pub const ROUTES:&[(&str, &str, &str, &str)] = &[ #(#Quadruples),* ];
		},
		&Header_Asset::Fn(Route_Header_Text::Const),
	)
}

use super::*;
