//! # LibraryStore::Build::Projector::Render::Lifecycle::Subscriptions: the `Subscriptions` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the
//!   `Subscriptions` projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Subscriptions` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Projection::Subscription::Read(Store) |> Default);

	Ok(Model::Subscriptions::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
