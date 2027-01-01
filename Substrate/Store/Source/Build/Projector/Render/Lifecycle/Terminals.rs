//! # LibraryStore::Build::Projector::Render::Lifecycle::Terminals: the `Terminals` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Terminals` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Terminals` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Lifecycle::Terminal::Read(Store) |> Default);

	Ok(Model::Terminals::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
