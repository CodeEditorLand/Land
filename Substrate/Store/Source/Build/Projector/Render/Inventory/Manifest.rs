//! # LibraryStore::Build::Projector::Render::Inventory::Manifest: the `Manifest` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Manifest`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Manifest` projection from the store rows.
pub fn Fn(Store:&Path, Element:&str) -> Result<String, String> {

	let Routes = S!(crate::Contract::Route::Read(Store) |> Default);

	let Active = crate::Contract::Selection::Active::Fn(Store)?;

	let Capabilities = S!(crate::Contract::Capability::Read(Store) |> Default);

	let Compositions = S!(crate::Contract::Composition::Read(Store) |> Default);

	let (Rails, _) = crate::Flow::Rail::Reduce::Fn(
		&Capabilities,

		&Compositions,

		&Routes,

		&Active.Composition,

		&[],
	)
	.unwrap_or((Vec::new(), Vec::new()));

	Ok(match Compositions.iter().find(|Each| Each.ID == Active.Composition) {
		Some(Composition) => {
			let Manifest = crate::Build::Manifest::Derive_From_Rails::Fn(
				Composition,

				&Rails,

				&Capabilities,

				&Routes,
			);

			Model::Manifests::Fn(Element, "working-tree", &[Manifest])
		},

		None => String::new(),
	})
}

use std::path::Path;

use crate::Build::Model;
