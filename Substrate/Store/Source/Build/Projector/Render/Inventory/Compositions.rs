//! # LibraryStore::Build::Projector::Render::Inventory::Compositions: the `Compositions` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Compositions` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Compositions` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Composition::Read(Store) |> Default);

	Ok(Model::Compositions::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
