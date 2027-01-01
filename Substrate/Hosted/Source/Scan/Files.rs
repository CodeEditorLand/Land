//! # Hosted::Scan::Files: recursive filtered file listing in deterministic order
//!
//! ## Contract
//!
//! - `Fn(Directory, Options) -> Vec<PathBuf>`: every regular file below
//!   `Directory` passing `Options`, in depth-first name-sorted order;
//!   unreadable entries are skipped and a missing or unreadable root yields an
//!   empty list.
//! - `Try(Directory, Options) -> Result<Vec<PathBuf>, String>`: the same walk
//!   with `Options.Refuse_Errors` deciding whether unreadable directories and
//!   entries return `<path>: <error>` instead of being skipped.
//! - `Follow_Links` false uses `symlink_metadata` and skips symbolic links (the
//!   `Hosted::Digest::Tree` and validator behaviour); true uses `metadata` and
//!   follows them (the collector behaviour).
//! - `MUST` sort every directory's entries by file name before descending and
//!   pushing, so callers observe one deterministic order on every filesystem.
//!
//! ## Limits
//!
//! - Reads directory entries with `std::fs::read_dir`; no directory-entry
//!   cache, so an unchanged tree still lists names (content reads and hashes
//!   are the cached work).
//! - Only regular files are returned; directories, symlinks (unless followed to
//!   a file) and special files are never listed.

use std::{
	ffi::OsString,
	path::{Path, PathBuf},
};

/// Recursively list files under `Directory`, ignoring scan errors.
pub fn Fn(
	Directory:&Path,

	Options:&super::Options::ScanOptionsRow<'_>,
) -> Vec<PathBuf> {

	match Try(Directory, Options) {
		Ok(Files) => Files,

		Err(_) => Vec::new(),
	}
}

/// Recursively list files under `Directory` in depth-first name-sorted order.
pub fn Try(
	Directory:&Path,

	Options:&super::Options::ScanOptionsRow<'_>,
) -> Result<Vec<PathBuf>, String> {

	let mut Found:Vec<PathBuf> = Vec::new();

	Visit(Directory, Options, &mut Found)?;

	Ok(Found)
}

fn Visit(
	Directory:&Path,

	Options:&super::Options::ScanOptionsRow<'_>,

	Found:&mut Vec<PathBuf>,
) -> Result<(), String> {

	let Entries = std::fs::read_dir(Directory)
		.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

	let mut Paths:Vec<(OsString, PathBuf)> = Entries
		.flatten()
		.map(|Entry| (Entry.file_name(), Entry.path()))
		.collect();

	Paths.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	for (Raw_Name, Full) in Paths {
		let Name = Raw_Name.to_string_lossy().into_owned();

		let Meta = if Options.Follow_Links {
			match std::fs::metadata(&Full) {
				Ok(Meta) => Meta,

				Err(Why) => {
					if Options.Refuse_Errors {
						return Err(format!("{}: {Why}", Full.display()));
					}

					continue;
				},
			}
		} else {
			match std::fs::symlink_metadata(&Full) {
				Ok(Meta) => Meta,

				Err(Why) => {
					if Options.Refuse_Errors {
						return Err(format!("{}: {Why}", Full.display()));
					}

					continue;
				},
			}
		};

		if !Options.Follow_Links && Meta.file_type().is_symlink() {
			continue;
		}

		if Meta.is_dir() {
			if Options
				.Skip_Directories
				.iter()
				.any(|Each| *Each == Name.as_str())

			{
				continue;
			}

			if Options
				.Skip_Directory_Prefix
				.iter()
				.any(|Prefix| Name.starts_with(*Prefix))

			{
				continue;
			}

			if let Some(Root) = Options.Root {
				if !Options.Excluded.is_empty()

					&& crate::Workspace::Excludes_Path(
						Root,

						Options.Excluded,

						&Full,
					) {
					continue;
				}
			}

			if let Err(Why) = Visit(&Full, Options, Found) {
				if Options.Refuse_Errors {
					return Err(Why);
				}
			}

			continue;
		}

		if !Meta.is_file() {
			continue;
		}

		if let Some(Skip) = Options.Skip_File {
			if Skip(Name.as_str()) {
				continue;
			}
		}

		if !Options.Extensions.is_empty() {
			let Extension =
				Full.extension().and_then(|Each| Each.to_str()).unwrap_or("");

			if !Options.Extensions.iter().any(|Each| *Each == Extension) {
				continue;
			}
		}

		if !Options.Suffixes.is_empty()

			&& !Options.Suffixes.iter().any(|Suffix| Name.ends_with(*Suffix))

		{
			continue;
		}

		if let Some(Max) = Options.Max_Bytes {
			match std::fs::metadata(&Full) {
				Ok(Metadata) if Metadata.len() <= Max => {},

				_ => continue,
			}
		}

		Found.push(Full);
	}

	Ok(())
}
