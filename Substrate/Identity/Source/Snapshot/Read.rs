//! # Identity::Snapshot::Read: read the working tree
//!
//! ## Contract
//!
//! - `Fn(&super::Inventory::IdentityInventory) ->
//!   super::Error::Result::ErrorResultType<Struct>`: opens the inventory's
//!   repository, reads every semantic package file from the `HEAD` tree,
//!   overlays the working-tree status entries that strip to the package and
//!   fall inside the inventory's semantic entries, hashing each file's content,
//!   and records the `HEAD` reference and commit as provenance.
//! - `MUST` keep the package-scoped semantic `Tree` independent of the commit
//!   hash and reference name: an unrelated-package commit changes only the
//!   provenance fields and leaves the revision identity stable.
//! - `MUST` hash file content only; modification time, size and index state
//!   never enter a tree entry.
//! - Refuses an inventory with no repository, a bare repository, a package
//!   outside the work tree, or an unreadable status or `HEAD` tree (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not update the index or read commit contents; status is read with
//!   `update_index(false)`.
//! - Git submodule (commit) entries are not regular blobs and do not enter the
//!   tree.

/// Read the working tree the inventory declares.
///
/// # Errors
///
/// Returns `Error::IdentityErrorEnum::Refused` when the inventory names no
/// repository, the repository has no work tree, or the package is outside it;
/// `Error::IdentityErrorEnum::Git` when the repository cannot be opened, its
/// status read or a `HEAD` tree entry read; and `Error::IdentityErrorEnum::IO`
/// when a changed file cannot be read for a reason other than `NotFound`.
pub fn Fn(
	Inventory: &super::super::Inventory::IdentityInventory,
) -> super::super::Error::Result::ErrorResultType<IdentitySnapshotRow> {
	let Package = PathBuf::from(&Inventory.Package);

	let Handle = match Inventory.Repository.is_empty() {
		true => {
			return Err(super::super::Error::IdentityErrorEnum::Refused(
				"the inventory declares no repository to snapshot".to_string(),
			));
		},

		false => {
			Repository::open(&Inventory.Repository).map_err(|Each| {
				super::super::Error::IdentityErrorEnum::Git(format!(
					"{} is not a repository the inventory can open: {Each}",
					Inventory.Repository
				))
			})?
		},
	};

	let Workdir = match Handle.workdir() {
		Some(Each) => Each.to_path_buf(),

		None => {
			return Err(super::super::Error::IdentityErrorEnum::Refused(
				"a bare repository has no working tree to snapshot".to_string(),
			));
		},
	};

	let Prefix: PathBuf = match Package.strip_prefix(&Workdir) {
		Ok(Each) => Each.to_path_buf(),

		Err(_) => {
			return Err(super::super::Error::IdentityErrorEnum::Refused(
				format!(
					"{} is outside the repository's working tree",
					Package.display()
				),
			));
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

	// Package-scoped semantic tree: every semantic package file at `HEAD`,
	// keyed by package-relative path and hashed by content. The commit hash and
	// reference name are provenance only and never enter the tree.
	let mut Base: BBTreeMap<String, super::super::Digest::IdentityDigest> =
		BBTreeMap::new();

	match Handle.head() {
		Ok(Head) => {
			let Commit_Object = Head.peel_to_commit().map_err(|Each| {
				super::super::Error::IdentityErrorEnum::Git(format!(
					"the repository HEAD is unreadable: {Each}"
				))
			})?;

			let Root = Commit_Object.tree().map_err(|Each| {
				super::super::Error::IdentityErrorEnum::Git(format!(
					"the repository HEAD tree is unreadable: {Each}"
				))
			})?;

			let Parts = Prefix_Parts(&Prefix)?;

			Collect_Head(&Handle, &Root, &Parts, "", Inventory, &mut Base)?;
		},

		Err(Each)
			if matches!(
				Each.code(),
				git2::ErrorCode::UnbornBranch | git2::ErrorCode::NotFound
			) => {},

		Err(Each) => {
			return Err(super::super::Error::IdentityErrorEnum::Git(format!(
				"the repository HEAD is unreadable: {Each}"
			)));
		},
	}

	let mut Options = StatusOptions::new();

	Options
		.include_untracked(true)
		.recurse_untracked_dirs(true)
		.include_ignored(false)
		.update_index(false);

	let Statuses = Handle.statuses(Some(&mut Options)).map_err(|Each| {
		super::super::Error::IdentityErrorEnum::Git(format!(
			"the working tree's status is unreadable: {Each}"
		))
	})?;

	let mut Changed: Vec<super::Entry::SnapshotEntryRow> = Vec::new();

	for Each in Statuses.iter() {
		let Relative = match Each
			.path()
			.ok()
			.and_then(|At| super::Status::Fn(&Prefix, At))
		{
			Some(Each) => Each,

			None => continue,
		};

		if !In_Inventory(Inventory, &Relative) {
			continue;
		}

		let Text = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

		let Digest = match Each.status().contains(Status::WT_DELETED) {
			true => None,

			false => super::File::Fn(&Package.join(&Relative))?,
		};

		match &Digest {
			Some(Each) => {
				Base.insert(Text.clone(), Each.clone());
			},

			None => {
				Base.remove(&Text);
			},
		}

		Changed.push(super::Entry::SnapshotEntryRow { Digest, Path: Text });
	}

	Changed.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	let Entries: Vec<super::Entry::SnapshotEntryRow> = Base
		.into_iter()
		.map(|(Path, Digest)| {
			super::Entry::SnapshotEntryRow { Digest: Some(Digest), Path }
		})
		.collect();

	Ok(IdentitySnapshotRow {
		Changed,

		Commit,

		Reference,

		Tree: super::Tree::SnapshotTree { Entries },
	})
}

/// The package prefix as normal path components.
fn Prefix_Parts(
	Prefix: &Path,
) -> super::super::Error::Result::ErrorResultType<Vec<String>> {
	let mut Parts: Vec<String> = Vec::new();

	for Part in Prefix.components() {
		match Part {
			std::path::Component::Normal(Name) => {
				match Name.to_str() {
					Some(Name) => Parts.push(Name.to_string()),

					None => {
						return Err(
							super::super::Error::IdentityErrorEnum::Refused(
								"the package path is not UTF-8".to_string(),
							),
						);
					},
				}
			},

			_ => {},
		}
	}

	Ok(Parts)
}

/// Collect every semantic package blob below one `HEAD` tree into `Out`.
fn Collect_Head(
	Repository: &Repository,

	Tree: &git2::Tree<'_>,

	Parts: &[String],

	Relative: &str,

	Inventory: &super::super::Inventory::IdentityInventory,

	Out: &mut BBTreeMap<String, super::super::Digest::IdentityDigest>,
) -> super::super::Error::Result::ErrorResultType<()> {
	if let Some((First, Rest)) = Parts.split_first() {
		let Some(Entry) = Tree.get_name(First) else {
			return Ok(());
		};

		if Entry.kind() != Some(git2::ObjectType::Tree) {
			return Ok(());
		}

		let Found = Repository.find_tree(Entry.id()).map_err(|Each| {
			super::super::Error::IdentityErrorEnum::Git(format!(
				"HEAD tree `{First}`: {Each}"
			))
		})?;

		return Collect_Head(
			Repository, &Found, Rest, Relative, Inventory, Out,
		);
	}

	for Entry in Tree.iter() {
		let Ok(Name) = Entry.name() else {
			continue;
		};

		let At = match Relative.is_empty() {
			true => Name.to_string(),

			false => format!("{Relative}/{Name}"),
		};

		match Entry.kind() {
			Some(git2::ObjectType::Tree) => {
				if Relative.is_empty()
					&& !In_Inventory(Inventory, Path::new(&At))
				{
					continue;
				}

				let Found =
					Repository.find_tree(Entry.id()).map_err(|Each| {
						super::super::Error::IdentityErrorEnum::Git(format!(
							"HEAD tree `{At}`: {Each}"
						))
					})?;

				Collect_Head(Repository, &Found, &[], &At, Inventory, Out)?;
			},

			Some(git2::ObjectType::Blob) => {
				if !In_Inventory(Inventory, Path::new(&At)) {
					continue;
				}

				let Blob =
					Repository.find_blob(Entry.id()).map_err(|Each| {
						super::super::Error::IdentityErrorEnum::Git(format!(
							"HEAD blob `{At}`: {Each}"
						))
					})?;

				Out.insert(
					At,
					super::super::Digest::IdentityDigest::Fn(Blob.content()),
				);
			},

			_ => {},
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use git2::{Repository, Status, StatusOptions};

use super::IdentitySnapshotRow;

/// Whether one package-relative path is inside the inventory's semantic
/// entries: the same set the build script watches. A change outside it
/// (documentation, tests, generated/cache trees) does not move the revision.
fn In_Inventory(
	Inventory: &super::super::Inventory::IdentityInventory,

	Relative: &Path,
) -> bool {
	let Text = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

	if Inventory.Files.iter().any(|Each| Each == &Text) {
		return true;
	}

	let First = Text.split('/').next().unwrap_or("");

	Inventory.Directories.iter().any(|Each| Each == First)
}
