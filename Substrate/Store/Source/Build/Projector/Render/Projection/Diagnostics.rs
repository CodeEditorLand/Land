//! # LibraryStore::Build::Projector::Render::Projection::Diagnostics: the `Diagnostics` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Diagnostics` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Diagnostics` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Build::Check::Read_Diagnostics::Fn(Store) |> Default);

	Ok(Model::Diagnostics::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
