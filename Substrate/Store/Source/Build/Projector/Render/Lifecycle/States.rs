//! # LibraryStore::Build::Projector::Render::Lifecycle::States: the `States` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `States`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `States` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Lifecycle::Machine::Read(Store) |> Default);

	Ok(Model::States::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
