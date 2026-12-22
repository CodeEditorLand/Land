//! # LibraryStore::Projector::Render::Replay: the `Replay` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Replay`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

use std::path::Path;

use crate::Model;

/// Renders the `Replay` projection from the store rows.
pub fn Fn(Store:&Path, Element:&str) -> Result<String, String> {

	let State = crate::Replay::Fn(Store)?;

	Ok(Model::Replay(Element, "working-tree", &State))
}
