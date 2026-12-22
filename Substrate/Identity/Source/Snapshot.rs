//! # Identity::Snapshot: which source, exactly
//!
//! ## Contract
//!
//! - `Struct` records the `HEAD` reference, the commit it resolves to (empty
//!   when unborn), and every changed `Entry` sorted by `Path`.
//! - `Fn(&super::Inventory::Struct) -> super::Error::Result::Type<Struct>`:
//!   opens the inventory's repository and reads status entries that strip to
//!   the package, hashing each working-tree file.
//! - `MUST` record only package-relative paths and working-tree byte digests;
//!   `MUST NOT` record a modification time or which side of the index a change
//!   was on.
//! - `MUST` skip ignored files, paths outside the package, and entries whose
//!   relative path is empty.
//! - Refuses an inventory with no repository, a bare repository, a package
//!   outside the work tree, or an unreadable status (mechanism: `Result`).
//! - Refuses an absent file as `Digest: None` (mechanism: `Option`), and
//!   reports other IO failures (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not include ignored files or files outside the package.
//! - Does not update the index or read commit contents; status is read with
//!   `update_index(false)`.
//! - A repository with no commit yields `Reference = "HEAD"` and `Commit = ""`.
//!
//! Because: a commit alone does not identify a dirty working tree.
//!
//! Implementation detail: `Status` and `File` are used by `Fn` alone.
//!
//! Cohesive mechanism: `Struct` and `Fn` are the snapshot value and its reader.

use std::path::{Path, PathBuf};

use git2::{Repository, Status, StatusOptions};

pub mod Digest;

pub mod Entry;

/// The source of one build, as a value.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	/// The reference `HEAD` names, or `HEAD` itself when it is detached.
	pub Reference:String,

	/// The commit the reference resolves to, or the empty string when unborn.
	pub Commit:String,

	/// Every status entry that strips to the package, sorted by path.
	pub Changed:Vec<Entry::Struct>,
}

impl super::Canonical::sealed::Sealed for Struct {}

impl super::Canonical::Value for Struct {}

/// Read the working tree the inventory declares.
///
/// # Errors
///
/// Returns `Error::Enum::Refused` when the inventory names no repository, the
/// repository has no work tree, or the package is outside it;
/// `Error::Enum::Git` when the repository cannot be opened or its status read;
/// and `Error::Enum::IO` when a changed file cannot be read for a reason other
/// than `NotFound`.
pub fn Fn(
	Inventory:&super::Inventory::Struct,
) -> super::Error::Result::Type<Struct> {

	let Package = PathBuf::from(&Inventory.Package);

	let Handle = match Inventory.Repository.is_empty() {
		true => {
			return Err(super::Error::Enum::Refused(
				"the inventory declares no repository to snapshot".to_string(),
			));
		},

		false => {
			Repository::open(&Inventory.Repository).map_err(|Each| {
				super::Error::Enum::Git(format!(
					"{} is not a repository the inventory can open: {Each}",

					Inventory.Repository
				))
			})?
		},
	};

	let Workdir = match Handle.workdir() {
		Some(Each) => Each.to_path_buf(),

		None => {
			return Err(super::Error::Enum::Refused(
				"a bare repository has no working tree to snapshot".to_string(),
			));
		},
	};

	let Prefix:PathBuf = match Package.strip_prefix(&Workdir) {
		Ok(Each) => Each.to_path_buf(),

		Err(_) => {
			return Err(super::Error::Enum::Refused(format!(
				"{} is outside the repository's working tree",

				Package.display()
			)));
		},
	};

	let (Reference, Commit) = match Handle.head() {
		Ok(Each) => {
			(
				Each.symbolic_target()
					.ok()
					.flatten()
					.unwrap_or("HEAD")
					.to_string(),

				M!(Each.target().map(|Each| Each.to_string()) |> Default),
			)
		},

		Err(_) => ("HEAD".to_string(), String::new()),
	};

	let mut Options = StatusOptions::new();

	Options
		.include_untracked(true)
		.recurse_untracked_dirs(true)
		.include_ignored(false)
		.update_index(false);

	let Statuses = Handle.statuses(Some(&mut Options)).map_err(|Each| {
		super::Error::Enum::Git(format!(
			"the working tree's status is unreadable: {Each}"
		))
	})?;

	let mut Changed:Vec<Entry::Struct> = Vec::new();

	for Each in Statuses.iter() {
		let Relative = match Each.path().ok().and_then(|At| Status(&Prefix, At))

		{
			Some(Each) => Each,

			None => continue,
		};

		Changed.push(Entry::Struct {
			Digest:match Each.status().contains(Status::WT_DELETED) {
				true => None,

				false => File(&Package.join(&Relative))?,
			},

			Path:Relative.to_string_lossy().replace('\\', "/"),
		});
	}

	Changed.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Struct { Changed, Commit, Reference })
}

/// The package-relative path of one status entry, or none when it is outside
/// the prefix or equals it.
fn Status(Prefix:&Path, At:&str) -> Option<PathBuf> {

	let Relative = Path::new(At).strip_prefix(Prefix).ok()?.to_path_buf();

	match Relative.as_os_str().is_empty() {
		true => None,

		false => Some(Relative),
	}
}

/// The digest of one file's working-tree bytes, or none when it is gone.
///
/// A path git lists can be absent by the time it is read - another process
/// deletes it, or it was staged and then removed. Absent is a fact the entry
/// can state; a permission or encoding failure is not, so only `NotFound`
/// becomes `None`.
fn File(At:&Path) -> super::Error::Result::Type<Option<super::Digest::Type>> {

	let Bytes = M!(Take_Ok(std::fs::read(At), Each, Each, {
		match Each.kind() {
			std::io::ErrorKind::NotFound => return Ok(None),

			_ => {
				return Err(super::Error::Enum::IO(format!(
					"{}: {Each}",

					At.display()
				)));
			},
		}
	}));

	Ok(Some(super::Digest::Type::Fn(&Bytes)))
}
