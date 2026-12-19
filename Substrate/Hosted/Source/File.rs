//! # Hosted::File: file reads, writes, copies and directory setup
//!
//! ## What this is
//!
//! One owner for filesystem side effects: `Read`/`Read_Optional`/`Bytes` read
//! a file, `Write` creates missing parent directories and writes text, `Copy`
//! creates the destination parent and copies, `Ensure` creates a directory,
//! `Clear` wipes and recreates one, and `Canonical` resolves a path. JSON files
//! go through `Hosted::JSON`, which uses this module for I/O.
//!
//! ## What it refuses
//!
//! - An unreadable or unwritable path: returned as `Err`.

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
	Projective::File::Write_Changed(Path, Text).map(|_| ())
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
