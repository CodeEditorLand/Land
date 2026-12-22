//! # LibraryStore::Projector::Render::Terminals: the `Terminals` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Terminals` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

use std::path::Path;

use crate::Model;

/// Renders the `Terminals` projection from the store rows.
pub fn Fn(Store:&Path, Element:&str) -> Result<String, String> {

	let Rows = S!(crate::Terminal::Read(Store) |> Default);

	Ok(Model::Terminals(Element, "working-tree", &Rows))
}
