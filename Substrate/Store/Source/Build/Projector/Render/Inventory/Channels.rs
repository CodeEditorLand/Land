//! # LibraryStore::Build::Projector::Render::Inventory::Channels: the `Channels` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Channels`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Channels` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Channel::Read(Store) |> Default);

	Ok(Model::Channels::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
