//! # LibraryStore::Build::Projector::Render::Projection::Family: the `Family` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>, <Name>) -> Result<String, String>`: renders the
//!   named family's projection through `Projective::Render::Family::Fn`.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the named family's projection through
/// `Projective::Render::Family::Fn`.
pub fn Fn(Store: &Path, Element: &str, Name: &str) -> Result<String, String> {
	let One = crate::Foundation::Family::All::Fn()
		.into_iter()
		.find(|Each| Each.Name() == Name)
		.ok_or_else(|| format!("family `{Name}` is not declared"))?;

	let Rows = (One.Hooks.Rows)(Store)?;

	Ok(Projective::Render::Family::Fn(Element, "working-tree", &One, &Rows))
}

use std::path::Path;
