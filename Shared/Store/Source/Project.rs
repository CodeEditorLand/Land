//! # Store::Project: the derivation, written down and recorded
//!
//! ## What this is
//!
//! Takes text a derivation produced (`Derive::Notice`, and later `Model`) and
//! makes it two things at once: a **file** on disk, and an **artefact record**
//! in the store whose digest covers those bytes.
//!
//! ## Why it exists
//!
//! A derivation that exists only in memory cannot be read, diffed, published or
//! verified - which is the state the Notice was in until 2026-12-15: generated
//! at compile time, visible only through `cargo expand`. Projecting it makes
//! the derivation an artefact like any other, addressable by digest, so a
//! consumer can check the recipe it was given.
//!
//! ## What it refuses
//!
//! - An empty path: a projection nobody can name cannot be published, and
//!   publishing it under a blank address would record a phantom.
//! - A path outside a directory that does not exist: the parent is created, but
//!   a path that resolves to nothing is refused by `Publish` rather than
//!   recorded.
//! - Text that does not end in a newline: a file without a trailing newline is
//!   not what the rest of this workspace writes, and the difference shows up as
//!   a spurious diff on every regeneration.

use std::path::Path;

use crate::Publish::Published;

/// Write one derivation and publish it.
pub fn Fn(
	Store:&Path,

	At:&Path,

	Element:&str,

	Kind:&str,

	Text:&str,
) -> Result<Published, String> {
	if At.as_os_str().is_empty() {
		return Err(String::from(
			"a projection needs an address: text nobody can find is not a \
			 projection",
		));
	}

	if !Text.ends_with('\n') {
		return Err(format!(
			"projection of {Element}/{Kind} does not end in a newline: every \
			 file this workspace writes does"
		));
	}

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent)
			.map_err(|Each| format!("{}: {Each}", Parent.display()))?;
	}

	std::fs::write(At, Text)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	// The record's digest covers the bytes just written, so the store says what
	// landed rather than what was intended.
	crate::Publish::Fn(Store, Element, Kind, &At.to_string_lossy(), "")
}
