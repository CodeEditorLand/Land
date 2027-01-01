//! # LibraryStore::Build::Projector::Render::Projection::Checks: the `Checks` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Checks`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Checks` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Build::Check::Read(Store) |> Default);

	Ok(Model::Checks::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
