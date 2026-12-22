//! # LibraryStore::Projector::Render::Requirement: the `Requirement` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Requirement` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

use std::path::Path;

use crate::Model;

/// Renders the `Requirement` projection from the store rows.
pub fn Fn(Store:&Path, Element:&str) -> Result<String, String> {

	let Rows = crate::Spec::Record();

	Ok(Model::Requirement(Element, "working-tree", &Rows))
}
