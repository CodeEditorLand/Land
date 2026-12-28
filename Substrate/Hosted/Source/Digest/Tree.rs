//! # Hosted::Digest::Tree: deterministic SHA-256 of file trees and globs
//!
//! ## Contract
//!
//! - `File(Path) -> Result<(String, u64), String>`: SHA-256 of the raw file
//!   bytes and the byte length, routed through the opt-in metadata-validated
//!   digest memo (`Derivation::Incremental::File_Digest_IO`).
//! - `Directory(Dir) -> Result<(String, u64), String>`: SHA-256 over the sorted
//!   `<relative-path> NUL <file-sha256> LF` rows of every regular file below
//!   `Dir`; `Bytes` is the total file-byte count.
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
//! - Glob patterns use `globset` syntax (character classes, brace alternation,
//!   `**`), not `Hosted::Glob`'s reduced matcher.
//! - A tree with no files digests the empty byte string; an empty glob result
//!   is reported as the empty digest `("", 0)` rather than the digest of empty
//!   bytes, matching the owning generation ledger's missing-glob convention.

use std::path::{Path, PathBuf};

const SKIP_DIRECTORIES:&[&str] =
	&["Target", "target", "node_modules", ".git", "bin", "obj", "dist", "out"];

/// SHA-256 and byte length of one file.
pub fn File(Path:&Path) -> Result<(String, u64), String> {

	crate::Derivation::Incremental::File_Digest_IO(Path)
		.map_err(|Why| format!("{}: {Why}", Path.display()))
}

fn Visit(
	Base:&Path,

	At:&Path,

	Out:&mut Vec<(String, PathBuf)>,
) -> Result<(), String> {

	let Entries = std::fs::read_dir(At)
		.map_err(|Why| format!("{}: {Why}", At.display()))?;

	let mut Paths:Vec<PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = Entry.map_err(|Why| format!("{}: {Why}", At.display()))?;

		Paths.push(Entry.path());
	}

	Paths.sort();

	for Path in Paths {
		let Meta = std::fs::symlink_metadata(&Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		if Meta.file_type().is_symlink() {
			continue;
		}

		if Meta.is_dir() {
			let Name = Path
				.file_name()
				.map(|Each| Each.to_string_lossy().into_owned())
				.unwrap_or_default();

			if SKIP_DIRECTORIES.iter().any(|Each| *Each == Name) {
				continue;
			}

			Visit(Base, &Path, Out)?;
		} else if Meta.is_file() {
			let Relative = Path
				.strip_prefix(Base)
				.map_err(|Why| format!("{}: {Why}", Path.display()))?;

			let Parts:Vec<String> = Relative
				.components()
				.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
				.collect();

			Out.push((Parts.join("/"), Path));
		}
	}

	Ok(())
}

fn Files_Of(Base:&Path) -> Result<Vec<(String, PathBuf)>, String> {

	let mut Out:Vec<(String, PathBuf)> = Vec::new();

	Visit(Base, Base, &mut Out)?;

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Out)
}

fn Rows(Files:&[(String, PathBuf)]) -> Result<(String, u64), String> {

	// Hash files with the bounded worker pool, then aggregate the canonical
	// rows strictly in sorted `Files` order: the digest bytes are identical to
	// the sequential loop regardless of scheduling or worker count.
	let Workers = crate::Derivation::Incremental::Workers();

	let Digests = match crate::Derivation::Incremental::Parallel_Try_Map(
		Files,

		Workers,

		|_, Each| File(&Each.1),

		None,
	) {
		crate::Derivation::Incremental::Map_Outcome::Completed(Values) => {
			Values
		},

		crate::Derivation::Incremental::Map_Outcome::Failed(Why) => {
			return Err(Why);
		},

		crate::Derivation::Incremental::Map_Outcome::Cancelled => {
			return Err(String::from("file digest cancelled"));
		},
	};

	let mut Buffer:Vec<u8> = Vec::new();

	let mut Total:u64 = 0;

	for ((Relative, _), (SHA, Bytes)) in Files.iter().zip(Digests) {
		Buffer.extend_from_slice(Relative.as_bytes());

		Buffer.push(0);

		Buffer.extend_from_slice(SHA.as_bytes());

		Buffer.push(b'\n');

		Total += Bytes;
	}

	Ok((crate::Digest::Bytes::Fn(&Buffer), Total))
}

/// Digest one directory tree.
pub fn Directory(Dir:&Path) -> Result<(String, u64), String> {

	let Files = Files_Of(Dir)?;

	Rows(&Files)
}

/// Digest the files matched by one root-relative glob pattern.
pub fn Glob(Root:&Path, Pattern:&str) -> Result<(String, u64), String> {

	let Glob = globset::Glob::new(Pattern)
		.map_err(|Why| format!("glob `{Pattern}`: {Why}"))?;

	let Matcher = Glob.compile_matcher();

	let Prefix = Pattern.split(['*', '?', '[']).next().unwrap_or("");

	let Base_Relative = match Prefix.rfind('/') {
		Some(At) => &Prefix[..At],

		None => "",
	};

	let Base = match Base_Relative.is_empty() {
		true => Root.to_path_buf(),

		false => Root.join(Base_Relative),
	};

	if !Base.is_dir() {
		return Ok((String::new(), 0));
	}

	let mut Matched:Vec<(String, PathBuf)> = Vec::new();

	for (Relative, Path) in Files_Of(&Base)? {
		let Full = match Base_Relative.is_empty() {
			true => Relative,

			false => format!("{Base_Relative}/{Relative}"),
		};

		if Matcher.is_match(Full.as_str()) {
			Matched.push((Full, Path));
		}
	}

	Matched.sort_by(|A, B| A.0.cmp(&B.0));

	Rows(&Matched)
}
