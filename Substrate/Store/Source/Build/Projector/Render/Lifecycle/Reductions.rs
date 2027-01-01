//! # LibraryStore::Build::Projector::Render::Lifecycle::Reductions: the `Reductions` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Reductions` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Reductions` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Flow::Reduction::Read(Store) |> Default);

	Ok(Model::Reductions::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
