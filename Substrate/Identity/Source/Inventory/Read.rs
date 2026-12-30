//! # Identity::Inventory::Read: the inputs a build declares it read
//!
//! ## Contract
//!
//! - `Fn(<Package>) -> Error::Result::Type<Struct>`: read the package root,
//!   skip git-ignored entries, probe the nearest lockfile above the package,
//!   record repository references and declare the fixed environment names.
//! - `MUST` declare the lockfile once: in `Files` when found or in `Absent`
//!   when absent.
//! - `MUST` keep package files relative to the package and only the lockfile
//!   absolute.
//! - Absolute paths stored in the inventory (`Package`, `Repository`, `Lock`,
//!   `References`, `Absent`) MUST use `/` separators (mechanism: `Slashed`).
//! - `MUST` record an empty `Repository` when the package belongs to no
//!   repository (mechanism: `Default` fallback).
//! - Refuses an unreadable package directory or entry (mechanism: `Result` with
//!   `Error::Enum::IO`).
//!
//! ## Limits
//!
//! - Does not watch files created at the package root after the inventory is
//!   read, and does not watch absent paths.

/// The inventory of the package the caller names.
///
/// # Errors
///
/// Returns `Err` when the package directory or one of its entries cannot be
/// read.
pub fn Fn(Package:&Path) -> super::super::Error::Result::Type<Struct> {

	let mut Files:Vec<String> = Vec::new();

	let mut Directories:Vec<String> = Vec::new();

	let mut References:Vec<String> = Vec::new();

	let Handle = git2::Repository::discover(Package).ok();

	let Workdir = Handle
		.as_ref()
		.and_then(|Each| Each.workdir())
		.map(|Each| Each.to_path_buf());

	let Prefix = match (
		&Workdir,

		Package.strip_prefix(Workdir.as_deref().unwrap_or(Package)),
	) {
		(Some(_), Ok(Each)) => Some(Each.to_path_buf()),

		_ => None,
	};

	let (Lock, Absent) = super::Lockfile::Fn(Package);

	let Entries = std::fs::read_dir(Package).map_err(|Each| {
		super::super::Error::Enum::IO(format!("{}: {Each}", Package.display()))
	})?;

	let mut Root:Vec<(String, bool)> = Vec::new();

	for Each in Entries {
		// An entry that cannot be read is a failure, not an omission: dropping
		// it would produce an inventory that claims to describe a directory it
		// could only partly see.
		let Each = Each.map_err(|Cause| {
			super::super::Error::Enum::IO(format!(
				"{}: {Cause}",

				Package.display()
			))
		})?;

		let Name = M!(Each.file_name() |> Lossy);

		// The lockfile is declared once, from its own probe: either it was
		// found and is in `Files` below, or it was absent and is in `Absent`.
		match Name.as_str() {
			"Cargo.lock" => continue,

			_ => {},
		}

		let At = match &Prefix {
			Some(Each) => Each.join(&Name),

			None => PathBuf::from(&Name),
		};

		match match &Handle {
			Some(Each) => Each.is_path_ignored(&At).unwrap_or(false),

			None => false,
		} {
			true => continue,

			false => {},
		}

		Root.push((Name, Each.path().is_dir()));
	}

	Root.sort();

	for (Name, IsDir) in Root {
		match IsDir {
			true => Directories.push(Name),

			false => Files.push(Name),
		}
	}

	match &Lock {
		Some(Each) => Files.push(Each.clone()),

		None => {},
	}

	match &Handle {
		Some(Each) => {
			let At = Each.path();

			for Each in ["HEAD", "refs", "packed-refs", "index"] {
				References.push(Slashed::Fn(&At.join(Each)));
			}
		},

		None => {},
	}

	Ok(Struct {
		Absent,
		Directories,
		Environment:vec![
			super::Variable::Fn("TARGET", Class::Enum::Cargo),
			super::Variable::Fn("HOST", Class::Enum::Cargo),
			super::Variable::Fn("PROFILE", Class::Enum::Cargo),
			super::Variable::Fn("OPT_LEVEL", Class::Enum::Cargo),
			super::Variable::Fn("DEBUG", Class::Enum::Cargo),
			super::Variable::Fn("CARGO_CFG_PANIC", Class::Enum::Cargo),
			super::Variable::Fn("CARGO_CFG_TARGET_FEATURE", Class::Enum::Cargo),
			super::Variable::Fn(
				"CARGO_ENCODED_RUSTFLAGS",

				Class::Enum::External,
			),
			super::Variable::Fn("RUSTFLAGS", Class::Enum::External),
			super::Variable::Fn("RUSTC", Class::Enum::External),
		],
		Files,
		Lock,
		Package:Slashed::Fn(Package),
		References,
		Repository:M!(Workdir.map(|Each| Slashed::Fn(&Each)) |> Default),
	})
}

use std::path::{Path, PathBuf};

use super::{Class, Environment, Slashed, Struct};
