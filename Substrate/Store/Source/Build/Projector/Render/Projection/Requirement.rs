//! # LibraryStore::Build::Projector::Render::Projection::Requirement: the `Requirement` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Requirement` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Requirement` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = crate::Foundation::Spec::Record::Fn();

	Ok(Model::Requirement::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
