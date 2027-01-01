//! # LibraryStore::Build::Projector::Render::Lifecycle::Selections: the `Selections` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Selections` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Selections` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Selection::Read(Store) |> Default);

	Ok(Model::Selections::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
