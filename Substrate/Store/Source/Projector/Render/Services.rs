//! # LibraryStore::Projector::Render::Services: the `Services` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Services`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

use std::path::Path;

use crate::Model;

/// Renders the `Services` projection from the store rows.
pub fn Fn(Store:&Path, Element:&str) -> Result<String, String> {

	let Rows = S!(crate::Service::Read(Store) |> Default);

	Ok(Model::Services(Element, "working-tree", &Rows))
}
