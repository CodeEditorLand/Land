//! # LibraryStore::Build::Projector::Render::Lifecycle::Machines: the `Machines` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Machines`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Machines` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Lifecycle::Machine::Read(Store) |> Default);

	Ok(Model::Machines::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
