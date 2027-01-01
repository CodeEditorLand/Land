//! # LibraryStore::Build::Projector::Render::Projection::Key: the `Key` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Key`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Key` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Inventory::Key::Read(Store) |> Default);

	Ok(Model::Key::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
