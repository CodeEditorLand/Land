//! # LibraryStore::Build::Projector::Render::Inventory::Rails: the `Rails` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Rails`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Rails` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Flow::Rail::Read(Store) |> Default);

	Ok(Model::Rails::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
