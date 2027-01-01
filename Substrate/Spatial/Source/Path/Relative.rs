//! # Spatial::Path::Relative: a path relative to a root
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Path>) -> Option<String>` MUST return the slash-normalised
//!   relative path of `Path` under `Root`, if any.
//!
//! ## Limits
//!
//! - None when `Path` is not under `Root`.

/// The slash-normalised relative path of `Path` under `Root`, if any.
pub fn Fn(Root: &Path, Path: &Path) -> Option<String> {
	Path.strip_prefix(Root)
		.ok()
		.map(|Item| super::Slash::Fn(&Item.to_string_lossy()))
}

use std::path::Path;
