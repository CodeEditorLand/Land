//! # LibraryStore::Projector::Render::Receipts: the `Receipts` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Receipts`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

use std::path::Path;

use crate::Model;

/// Renders the `Receipts` projection from the store rows.
pub fn Fn(Store:&Path, Element:&str) -> Result<String, String> {

	let Rows = S!(crate::Receipt::Read(Store) |> Default);

	Ok(Model::Receipts(Element, "working-tree", &Rows))
}
