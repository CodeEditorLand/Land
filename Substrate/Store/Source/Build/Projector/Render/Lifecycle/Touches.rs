//! # LibraryStore::Build::Projector::Render::Lifecycle::Touches: the `Touches` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Touches`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Touches` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Flow::Rail::Read_Touches::Fn(Store) |> Default);

	Ok(Model::Touches::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
