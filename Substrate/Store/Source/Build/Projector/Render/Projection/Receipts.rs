//! # LibraryStore::Build::Projector::Render::Projection::Receipts: the `Receipts` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Receipts`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Receipts` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Workflow::Receipt::Read(Store) |> Default);

	Ok(Model::Receipts::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
