//! # Spatial::Path: slash-normalised path and segment helpers
//!
//! ## Contract
//!
//! - `Slash` MUST turn `\` into `/`.
//! - `Relative` MUST return the slash-normalised path under `Root`, or `None`;
//!   `Relative_Or` MUST fall back to the full slash-normalised path.
//! - `Strip_Suffix` MUST remove one trailing suffix when present.
//! - `Slug` MUST replace each listed character with `_`.
//!
//! ## Limits
//!
//! - Pure path/string arithmetic; no I/O.

use std::path::Path;

/// Normalises path separators to `/`.
pub fn Slash(Text:&str) -> String { Text.replace('\\', "/") }

/// The slash-normalised relative path of `Path` under `Root`, if any.
pub fn Relative(Root:&Path, Path:&Path) -> Option<String> {

	Path.strip_prefix(Root).ok().map(|Item| Slash(&Item.to_string_lossy()))
}

/// The slash-normalised relative path of `Path` under `Root`, or the full
/// slash-normalised path when `Path` is not under `Root`.
pub fn Relative_Or(Root:&Path, Path:&Path) -> String {

	Relative(Root, Path).unwrap_or_else(|| Slash(&Path.to_string_lossy()))
}

/// Removes one trailing `Suffix` when present.
pub fn Strip_Suffix<'a>(Text:&'a str, Suffix:&str) -> &'a str {

	Text.strip_suffix(Suffix).unwrap_or(Text)
}

/// Replaces every character in `Replace` with `_`.
pub fn Slug(Text:&str, Replace:&[char]) -> String {

	if Replace.is_empty() {
		return Text.to_string();
	}

	Text.replace(Replace, "_")
}
