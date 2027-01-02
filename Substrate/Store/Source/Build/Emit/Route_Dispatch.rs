//! # LibraryStore::Build::Emit::Route_Dispatch: the route dispatch table as generated Rust: one match arm per `Routed` route; an uncompiled capability is refused and gated arms carry `#[Rail::when]`

/// The route dispatch table as generated Rust: one match arm per `Routed`
/// route (`Command -> Some((Handler, Owner))`); a route whose capability is not
/// compiled is refused, and a capability-gated arm is emitted under its
/// `#[Rail::when("Capability/<ID>")]` attribute.
pub fn Fn(
	Rows: &[crate::Contract::Route::Type],

	Capabilities: &[crate::Contract::Capability::Type],
) -> Result<String, String> {
	let mut Arms: Vec<TokenStream> = Vec::new();

	for Each in Rows {
		if Each.State != "Routed" {
			continue;
		}

		let Command = &Each.Command;

		let Handler = &Each.Handler;

		let Owner = &Each.Owner;

		if Each.Capability.is_empty() {
			Arms.push(quote! {
				#Command => Some((#Handler, #Owner)),
			});

			continue;
		}

		let Found = Capabilities
			.iter()
			.find(|One| One.ID == Each.Capability)
			.ok_or_else(|| {
			format!(
				"route `{Command}` names unknown capability `{}`",
				Each.Capability
			)
		})?;

		S!(Guard(
			Found.Compiled && !Found.Feature.is_empty(),
			format!(
				"route `{Command}` depends on capability `{}`, which is not \
				 compiled",
				Each.Capability
			)
		));

		let Path = format!("Capability/{}", Found.ID);

		Arms.push(quote! {
			#[Rail::when(#Path)]
			#Command => Some((#Handler, #Owner)),
		});
	}

	Render::Fn(quote! {
		pub fn Dispatch(Command:&str) -> Option<(&'static str, &'static str)> {
			match Command {
				#(#Arms)*
				_ => None,
			}
		}
	})
}

use super::*;
