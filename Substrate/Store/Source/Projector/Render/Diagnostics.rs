//! # LibraryStore::Projector::Render::Diagnostics: the `Diagnostics` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Diagnostics` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

use std::path::Path;

use crate::Model;

/// Renders the `Diagnostics` projection from the store rows.
pub fn Fn(Store:&Path, Element:&str) -> Result<String, String> {

	let Rows = S!(crate::Check::Read_Diagnostics(Store) |> Default);

	Ok(Model::Diagnostics(Element, "working-tree", &Rows))
}
