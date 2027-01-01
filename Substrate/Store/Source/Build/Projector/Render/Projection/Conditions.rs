//! # LibraryStore::Build::Projector::Render::Projection::Conditions: the `Conditions` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Conditions` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Conditions` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Condition::Read(Store) |> Default);

	Ok(Model::Conditions::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
