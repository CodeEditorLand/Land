//! # LibraryStore::Build::Projector::Render::Projection::Replay: the `Replay` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Replay`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Replay` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let State = crate::Foundation::Replay::Fn(Store)?;

	Ok(Model::Replay::Fn(Element, "working-tree", &State))
}

use std::path::Path;

use crate::Build::Model;
