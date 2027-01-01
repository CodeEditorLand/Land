//! # Hosted::Digest::Tree: deterministic SHA-256 of file trees and globs
//!
//! ## Contract
//!
//! - `File(Path) -> Result<(String, u64), String>`: SHA-256 of the raw file
//!   bytes and the byte length, routed through the shared incremental scanner
//!   (`Hosted::Scan::Tree::File`, which uses `Hosted::Scan::File::Digest`).
//! - `Directory(Dir) -> Result<(String, u64), String>`: SHA-256 over the sorted
//!   `<relative-path> NUL <file-sha256> LF` rows of every regular file below
//!   `Dir`; `Bytes` is the total file-byte count.
//! - `Manifest(Dir) -> Result<Vec<u8>, String>`: the exact canonical row bytes
//!   `Directory` hashes, so a content-addressed object keyed by the directory
//!   digest is the directory manifest itself.
//! - `Parse_Manifest(Bytes) -> Result<Vec<(String, String)>, String>`: strict
//!   inverse of `Manifest`: sorted, unique, forward-slashed safe relative paths
//!   with canonical SHA-256 rows; any other bytes are refused.
//! - `Glob(Root, Pattern) -> Result<(String, u64), String>`: the same canonical
//!   rows over every file matching `Pattern`, relative to `Root`; empty `("",
//!   0)` when nothing matches or the pattern's base directory is absent.
//! - `MUST` sort rows by forward-slashed relative path and aggregate strictly
//!   in that order so the digest is independent of scheduling and worker count.
//! - `MUST` skip symbolic links and prune build/cache directory names
//!   (`Target`, `target`, `node_modules`, `.git`, `bin`, `obj`, `dist`, `out`).
//!
//! ## Limits
//!
//! - Walks regular files only; directory entries themselves are not hashed.
//! - The tree/glob/file scanner, per-file stamp cache and directory-digest
//!   reuse are owned by `Hosted::Scan::Tree`; this module is the canonical
//!   digest facade plus the strict manifest parser.
//! - Glob patterns use `globset` syntax (character classes, brace alternation,
//!   `**`), not `Hosted::Glob`'s reduced matcher.
//! - A tree with no files digests the empty byte string; an empty glob result
//!   is reported as the empty digest `("", 0)` rather than the digest of empty
//!   bytes, matching the owning generation ledger's missing-glob convention.

use std::path::Path;

/// SHA-256 and byte length of one file.
pub fn File(Path: &Path) -> Result<(String, u64), String> {
	crate::Scan::Tree::File(Path)
}

/// Digest one directory tree.
pub fn Directory(Dir: &Path) -> Result<(String, u64), String> {
	crate::Scan::Tree::Directory(Dir)
}

/// The canonical manifest bytes of one directory tree: the exact bytes
/// `Directory` hashes.
pub fn Manifest(Dir: &Path) -> Result<Vec<u8>, String> {
	crate::Scan::Tree::Manifest(Dir)
}

/// Parse canonical directory manifest bytes into sorted `(relative-path,
/// file-sha256)` rows; strict inverse of `Manifest`.
pub fn Parse_Manifest(Bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
	if Bytes.is_empty() {
		return Ok(Vec::new());
	}

	let Text = std::str::from_utf8(Bytes)
		.map_err(|_| String::from("manifest: invalid UTF-8"))?;

	let Body = Text
		.strip_suffix('\n')
		.ok_or_else(|| String::from("manifest: missing trailing newline"))?;

	if Body.is_empty() {
		return Err(String::from("manifest: empty row"));
	}

	let Lines: Vec<&str> = Body.split('\n').collect();

	// Every row's separator, safe-path and canonical-digest validation is
	// independent; validate rows concurrently on the shared Hosted Rayon pool
	// (wasm sequential) and fold in row order below so the first error and the
	// strict sorted check match a sequential pass.
	let Check_Line = |Line: &str| -> Result<(String, String), String> {
		let (Relative, SHA) = Line
			.split_once('\0')
			.ok_or_else(|| String::from("manifest: row has no separator"))?;

		if !Safe_Relative(Relative) {
			return Err(format!("manifest: unsafe path `{Relative}`"));
		}

		if !crate::Digest::Is_Canonical::Fn(SHA) {
			return Err(format!("manifest: invalid digest for `{Relative}`"));
		}

		Ok((Relative.to_string(), SHA.to_string()))
	};

	#[cfg(not(target_family = "wasm"))]
	let Parsed: Vec<Result<(String, String), String>> =
		crate::Execution::Rayon::Map(&Lines, |Line| Check_Line(Line));

	#[cfg(target_family = "wasm")]
	let Parsed: Vec<Result<(String, String), String>> =
		Lines.iter().map(|Line| Check_Line(Line)).collect();

	let mut Out: Vec<(String, String)> = Vec::new();

	let mut Previous: Option<String> = None;

	for Each in Parsed {
		let (Relative, SHA) = Each?;

		if let Some(Last) = &Previous {
			if Relative.as_str() <= Last.as_str() {
				return Err(format!(
					"manifest: rows not strictly sorted at `{Relative}`"
				));
			}
		}

		Previous = Some(Relative.clone());

		Out.push((Relative, SHA));
	}

	Ok(Out)
}

/// Whether a manifest row names one safe forward-slashed relative path.
fn Safe_Relative(Relative: &str) -> bool {
	if Relative.is_empty()
		|| Relative.starts_with('/')
		|| Relative.contains('\\')
		|| Relative.contains(':')
		|| Relative.contains('\0')
	{
		return false;
	}

	Relative
		.split('/')
		.all(|Part| !Part.is_empty() && Part != "." && Part != "..")
}

/// Digest the files matched by one root-relative glob pattern.
pub fn Glob(Root: &Path, Pattern: &str) -> Result<(String, u64), String> {
	crate::Scan::Tree::Glob(Root, Pattern)
}
