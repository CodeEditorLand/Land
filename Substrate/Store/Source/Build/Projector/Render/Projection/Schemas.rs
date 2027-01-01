//! # LibraryStore::Build::Projector::Render::Projection::Schemas: the `Schemas` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Schemas`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Schemas` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Schema::Read(Store) |> Default);

	Ok(Model::Schemas::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
