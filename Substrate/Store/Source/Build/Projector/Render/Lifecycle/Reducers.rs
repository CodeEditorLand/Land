//! # LibraryStore::Build::Projector::Render::Lifecycle::Reducers: the `Reducers` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Reducers`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Reducers` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Flow::Reducer::Read(Store) |> Default);

	Ok(Model::Reducers::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
