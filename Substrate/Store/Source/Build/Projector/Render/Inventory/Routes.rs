//! # LibraryStore::Build::Projector::Render::Inventory::Routes: the `Routes` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Routes`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Routes` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Route::Read(Store) |> Default);

	Ok(Model::Routes::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
