//! # LibraryStore::Build::Projector::Render::Inventory::Services: the `Services` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Services`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Services` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Service::Read(Store) |> Default);

	Ok(Model::Services::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
