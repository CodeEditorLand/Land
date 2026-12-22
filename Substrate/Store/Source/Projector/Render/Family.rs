//! # LibraryStore::Projector::Render::Family: the `Family` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>, <Name>) -> Result<String, String>`: renders the
//!   named family's projection through `Projective::Render::Family`.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

use std::path::Path;

/// Renders the named family's projection through `Projective::Render::Family`.
pub fn Fn(Store:&Path, Element:&str, Name:&str) -> Result<String, String> {

	let One = crate::Family::All()
		.into_iter()
		.find(|Each| Each.Name == Name)
		.ok_or_else(|| format!("family `{Name}` is not declared"))?;

	let Rows = (One.Rows)(Store)?;

	Ok(Projective::Render::Family(Element, "working-tree", &One, &Rows))
}
