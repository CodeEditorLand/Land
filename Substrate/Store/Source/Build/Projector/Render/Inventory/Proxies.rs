//! # LibraryStore::Build::Projector::Render::Inventory::Proxies: the `Proxies` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Proxies`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Proxies` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Contract::Proxy::Read(Store) |> Default);

	Ok(Model::Proxies::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
