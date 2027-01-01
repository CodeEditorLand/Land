//! # Spatial::Path::Relative_Or: relative or full slash-normalised path
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Path>) -> String` MUST return the slash-normalised relative
//!   path of `Path` under `Root`, or the full slash-normalised path when `Path`
//!   is not under `Root`.
//!
//! ## Limits
//!
//! - Falls back to the full path.

/// The slash-normalised relative path of `Path` under `Root`, or the full
/// slash-normalised path when `Path` is not under `Root`.
pub fn Fn(Root: &Path, Path: &Path) -> String {
	super::Relative::Fn(Root, Path)
		.unwrap_or_else(|| super::Slash::Fn(&Path.to_string_lossy()))
}

use std::path::Path;
