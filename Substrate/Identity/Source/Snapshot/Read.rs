//! # Identity::Snapshot::Read: read the working tree
//!
//! ## Contract
//!
//! - `Fn(&super::Inventory::Struct) -> super::Error::Result::Type<Struct>`:
//!   opens the inventory's repository and reads status entries that strip to
//!   the package, hashing each working-tree file.
//! - Refuses an inventory with no repository, a bare repository, a package
//!   outside the work tree, or an unreadable status (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not update the index or read commit contents; status is read with
//!   `update_index(false)`.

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
	Inventory:&super::super::Inventory::Struct,
) -> super::super::Error::Result::Type<Struct> {

	let Package = PathBuf::from(&Inventory.Package);

	let Handle = match Inventory.Repository.is_empty() {
		true => {
			return Err(super::super::Error::Enum::Refused(
				"the inventory declares no repository to snapshot".to_string(),
			));
		},

		false => {
			Repository::open(&Inventory.Repository).map_err(|Each| {
				super::super::Error::Enum::Git(format!(
					"{} is not a repository the inventory can open: {Each}",

					Inventory.Repository
				))
			})?
		},
	};

	let Workdir = match Handle.workdir() {
		Some(Each) => Each.to_path_buf(),

		None => {
			return Err(super::super::Error::Enum::Refused(
				"a bare repository has no working tree to snapshot".to_string(),
			));
		},
	};

	let Prefix:PathBuf = match Package.strip_prefix(&Workdir) {
		Ok(Each) => Each.to_path_buf(),

		Err(_) => {
			return Err(super::super::Error::Enum::Refused(format!(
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
		super::super::Error::Enum::Git(format!(
			"the working tree's status is unreadable: {Each}"
		))
	})?;

	let mut Changed:Vec<super::Entry::Struct> = Vec::new();

	for Each in Statuses.iter() {
		let Relative = match Each
			.path()
			.ok()
			.and_then(|At| super::Status::Fn(&Prefix, At))

		{
			Some(Each) => Each,

			None => continue,
		};

		Changed.push(super::Entry::Struct {
			Digest:match Each.status().contains(Status::WT_DELETED) {
				true => None,

				false => super::File::Fn(&Package.join(&Relative))?,
			},

			Path:Hosted::Path::Slash::Fn(&Relative.to_string_lossy()),
		});
	}

	Changed.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Struct { Changed, Commit, Reference })
}

use std::path::PathBuf;

use git2::{Repository, Status, StatusOptions};

use super::Struct;
