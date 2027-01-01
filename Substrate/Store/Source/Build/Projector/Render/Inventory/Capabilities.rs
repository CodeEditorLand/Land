//! # LibraryStore::Build::Projector::Render::Inventory::Capabilities: the `Capabilities` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Capabilities` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Capabilities` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Capability::Read(Store) |> Default);

	Ok(Model::Capabilities::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
