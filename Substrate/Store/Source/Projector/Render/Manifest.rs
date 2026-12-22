//! # LibraryStore::Projector::Render::Manifest: the `Manifest` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Manifest`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

use std::path::Path;

use crate::Model;

/// Renders the `Manifest` projection from the store rows.
pub fn Fn(Store:&Path, Element:&str) -> Result<String, String> {

	let Routes = S!(crate::Route::Read(Store) |> Default);

	let Active = crate::Selection::Active(Store)?;

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Compositions = S!(crate::Composition::Read(Store) |> Default);

	let (Rails, _) = crate::Rail::Reduce(
		&Capabilities,

		&Compositions,

		&Routes,

		&Active.Composition,

		&[],
	)
	.unwrap_or((Vec::new(), Vec::new()));

	Ok(match Compositions.iter().find(|Each| Each.ID == Active.Composition) {
		Some(Composition) => {
			let Manifest = crate::Manifest::Derive_From_Rails(
				Composition,

				&Rails,

				&Capabilities,

				&Routes,
			);

			Model::Manifests(Element, "working-tree", &[Manifest])
		},

		None => String::new(),
	})
}
