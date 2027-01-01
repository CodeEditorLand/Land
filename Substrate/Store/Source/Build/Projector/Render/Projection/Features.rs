//! # LibraryStore::Build::Projector::Render::Projection::Features: the `Features` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Features`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Features` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Feature::Read(Store) |> Default);

	Ok(Model::Features::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
