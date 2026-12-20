//! # Hosted::File: file reads, writes, copies and directory setup
//!
//! ## Contract
//!
//! - `Read(<Path>) -> Result<String, String>`: reads UTF-8 text.
//! - `Read_Optional(<Path>) -> Option<String>`: `None` when unreadable.
//! - `Bytes(<Path>) -> Result<Vec<u8>, String>`: reads raw bytes.
//! - `Write(<Path>, <Text>) -> Result<(), String>`: creates parent directories
//!   and skips the write when the bytes already match.
//! - `Ensure(<Dir>) -> Result<(), String>`: creates the directory and missing
//!   parents.
//! - `Clear(<Dir>) -> Result<(), String>`: removes `<Dir>` if present, then
//!   recreates it empty.
//! - `Copy(<From>, <To>) -> Result<(), String>`: creates the destination
//!   parent, then copies.
//! - `Canonical(<Path>) -> PathBuf`: canonicalises, falling back to `<Path>`
//!   itself when it cannot.
//! - `Resolve_Marked(<Dir>, <Subdir>, <Markers>) -> PathBuf`: returns `<Dir>`
//!   when any marker file exists directly under it, else `<Dir>/<Subdir>` when
//!   any marker exists there, else `<Dir>`.
//! - Refuses an unreadable or unwritable path as `Err(String)` (mechanism:
//!   `Result`); `Canonical` and `Clear`'s removal step never error.
//!
//! ## Limits
//!
//! - `Clear` discards the error from removing the old directory.
//! - `Canonical` hides a canonicalisation failure behind the original path.
//! - JSON files go through `Hosted::JSON`, which uses this module for I/O.

use std::path::{Path, PathBuf};

/// Reads a file as UTF-8 text.
pub fn Read(Path:&Path) -> Result<String, String> {

	std::fs::read_to_string(Path).map_err(|Error| Error.to_string())
}

/// Reads a file as UTF-8 text, returning `None` when unreadable.
pub fn Read_Optional(Path:&Path) -> Option<String> {

	std::fs::read_to_string(Path).ok()
}

/// Reads a file as bytes.
pub fn Bytes(Path:&Path) -> Result<Vec<u8>, String> {

	std::fs::read(Path).map_err(|Error| Error.to_string())
}

/// Creates parent directories and writes `Text` to `Path` when the bytes
/// differ.
pub fn Write(Path:&Path, Text:&str) -> Result<(), String> {

	Write_Changed(Path, Text).map(|_| ())
}

/// Creates parent directories and writes `Text` to `Path` when the bytes
/// differ; answers whether the file changed.
pub fn Write_Changed(Path:&Path, Text:&str) -> Result<bool, String> {

	Write_Changed_Bytes(Path, Text.as_bytes())
}

/// Creates parent directories and writes `Bytes` to `Path` when they differ;
/// answers whether the file changed.
pub fn Write_Changed_Bytes(Path:&Path, Bytes:&[u8]) -> Result<bool, String> {

	match std::fs::read(Path) {
		Ok(Existing) if Existing == Bytes => {
			return Ok(false);
		},

		_ => {},
	}

	if let Some(Parent) = Path.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent)
				.map_err(|Error| format!("{}: {Error}", Parent.display()))?;
		}
	}

	std::fs::write(Path, Bytes)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	Ok(true)
}

/// Creates `Dir` and any missing parents.
pub fn Ensure(Dir:&Path) -> Result<(), String> {

	std::fs::create_dir_all(Dir).map_err(|Error| Error.to_string())
}

/// Removes `Dir` if present, then recreates it empty.
pub fn Clear(Dir:&Path) -> Result<(), String> {

	let _ = std::fs::remove_dir_all(Dir);

	std::fs::create_dir_all(Dir).map_err(|Error| Error.to_string())
}

/// Copies `From` to `To`, creating the destination parent.
pub fn Copy(From:&Path, To:&Path) -> Result<(), String> {

	if let Some(Parent) = To.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent)
				.map_err(|Error| Error.to_string())?;
		}
	}

	std::fs::copy(From, To).map(|_| ()).map_err(|Error| Error.to_string())
}

/// Canonicalises `Path`, falling back to the path itself when it cannot.
pub fn Canonical(Path:&Path) -> PathBuf {

	std::fs::canonicalize(Path).unwrap_or_else(|_| Path.to_path_buf())
}

/// Resolves the directory holding one of `Markers`: `Dir` itself when any
/// marker file exists directly under it, else `Dir/Subdir` when any marker
/// exists there, else `Dir`.
pub fn Resolve_Marked(Dir:&Path, Subdir:&str, Markers:&[&str]) -> PathBuf {

	let Has = |Base:&Path| Markers.iter().any(|Name| Base.join(Name).is_file());

	if Has(Dir) {
		return Dir.to_path_buf();
	}

	let Nested = Dir.join(Subdir);

	if Has(&Nested) {
		return Nested;
	}

	Dir.to_path_buf()
}
