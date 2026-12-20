//! # Hosted::Walk: directory listing and recursive file walking (walkdir)
//!
//! ## Contract
//!
//! - `Files(<Dir>, <Extension>) -> Vec<PathBuf>`: recursive files, optionally
//!   keeping one extension.
//! - `Files_Any_Skipping(<Dir>, <Extensions>, <Skip>) -> Vec<PathBuf>`:
//!   recursive files keeping any of `<Extensions>` (empty keeps all), never
//!   descending into directory names in `<Skip>`.
//! - `Files_Any_Result(<Dir>, <Extensions>) -> Result<Vec<PathBuf>, String>`:
//!   same filter, but walk errors are returned (mechanism: `Result`).
//! - `Files_Any(<Dir>, <Extensions>) -> Vec<PathBuf>`: `Files_Any_Skipping`
//!   with no skipped names.
//! - `Entries(<Dir>) -> Vec<PathBuf>`: direct children, sorted; a missing or
//!   unreadable directory yields an empty list (mechanism: `let Ok(...) else`).
//! - `Directories(<Dir>) -> usize`: counts direct child directories.
//! - `MUST` return every listing sorted so callers get a deterministic order.
//!
//! ## Limits
//!
//! - `Files`, `Files_Any`, `Files_Any_Skipping` and `Entries` skip unreadable
//!   entries and yield no error; only `Files_Any_Result` reports walk errors.
//! - `Directories` counts the entries `Entries` returns, not a separate walk.

use std::path::{Path, PathBuf};

/// Recursively lists files under `Dir`, optionally keeping one extension.
pub fn Files(Dir:&Path, Extension:Option<&str>) -> Vec<PathBuf> {

	match Extension {
		Some(Ext) => Files_Any(Dir, &[Ext]),

		None => Files_Any(Dir, &[]),
	}
}

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file. Directory names in `Skip` are not descended into.
pub fn Files_Any_Skipping(
	Dir:&Path,

	Extensions:&[&str],

	Skip:&[&str],
) -> Vec<PathBuf> {

	let mut Out:Vec<PathBuf> = walkdir::WalkDir::new(Dir)
		.into_iter()
		.filter_entry(|Item| {
			Item.depth() == 0
				|| !Item.file_type().is_dir()

				|| !Skip.contains(&Item.file_name().to_str().unwrap_or(""))
		})
		.filter_map(Result::ok)
		.filter(|Item| Item.file_type().is_file())
		.filter(|Item| {
			Extensions.is_empty()

				|| Item
					.path()
					.extension()
					.and_then(|Each| Each.to_str())
					.is_some_and(|Each| Extensions.contains(&Each))
		})
		.map(|Item| Item.into_path())
		.collect();

	Out.sort();

	Out
}

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file. Errors are returned rather than skipped.
pub fn Files_Any_Result(
	Dir:&Path,

	Extensions:&[&str],
) -> Result<Vec<PathBuf>, String> {

	let mut Out:Vec<PathBuf> = Vec::new();

	for Item in walkdir::WalkDir::new(Dir) {
		let Item = Item.map_err(|Error| Error.to_string())?;

		if !Item.file_type().is_file() {
			continue;
		}

		if !Extensions.is_empty()

			&& !Item
				.path()
				.extension()
				.and_then(|Each| Each.to_str())
				.is_some_and(|Each| Extensions.contains(&Each))

		{
			continue;
		}

		Out.push(Item.into_path());
	}

	Out.sort();

	Ok(Out)
}

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file.
pub fn Files_Any(Dir:&Path, Extensions:&[&str]) -> Vec<PathBuf> {

	Files_Any_Skipping(Dir, Extensions, &[])
}

/// Lists the direct children of `Dir`, sorted.
pub fn Entries(Dir:&Path) -> Vec<PathBuf> {

	let Ok(Items) = std::fs::read_dir(Dir) else {
		return Vec::new();
	};

	let mut Out:Vec<PathBuf> =
		Items.flatten().map(|Item| Item.path()).collect();

	Out.sort();

	Out
}

/// Counts the direct child directories of `Dir`.
pub fn Directories(Dir:&Path) -> usize {

	Entries(Dir).iter().filter(|Item| Item.is_dir()).count()
}
