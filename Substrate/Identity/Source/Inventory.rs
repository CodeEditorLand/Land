//! # Identity::Inventory: the inputs a build declares it read
//!
//! ## Contract
//!
//! - `Struct`: the package and repository, package-relative files and
//!   directories, declared environment names with their class, repository
//!   references, the absolute lockfile and recorded absent paths.
//! - `Fn(&Path) -> Error::Result::Type<Struct>`: read the package root, skip
//!   git-ignored entries, probe the nearest lockfile above the package, record
//!   repository references and declare the fixed environment names.
//! - `MUST` declare the lockfile once: in `Files` when found or in `Absent`
//!   when absent (mechanism: `Lockfile` probe; `Cargo.lock` skipped in the root
//!   loop).
//! - `MUST` keep package files relative to the package and only the lockfile
//!   absolute (mechanism: root entries use `file_name`; lockfile probe joins
//!   from the package).
//! - Absolute paths stored in the inventory (`Package`, `Repository`, `Lock`,
//!   `References`, `Absent`) MUST use `/` separators so the captured identity
//!   and `LAND_BUILD_IDENTITY_JSON` are the same text on every platform
//!   (mechanism: `Slashed`).
//! - `MUST` record an empty `Repository` when the package belongs to no
//!   repository (mechanism: `Default` fallback).
//! - Refuses an unreadable package directory or entry (mechanism: `Result` with
//!   `Error::Enum::IO`).
//!
//! ## Limits
//!
//! - Does not watch files created at the package root after the inventory is
//!   read; Cargo cannot name the package directory without also watching
//!   `Target/`, which every build writes.
//! - Does not watch absent paths; they are declared in `Absent` but emit no
//!   directive because Cargo treats a declared missing path as stale on every
//!   build.
//! - Does not include git-ignored entries.
//!
//! Because: Cargo invalidates a build script from `rerun-if-changed`
//! directives, and the identity is only correct if that list and the hashed
//! list are the same list.
//!
//! Implementation detail: `Variable` and `Lockfile` are used by `Fn` alone.

use std::path::{Path, PathBuf};

pub mod Class;

pub mod Directive;

pub mod Environment;

/// Everything one capture reads.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	/// The absolute package directory the capture reads from.
	pub Package:String,

	/// The absolute working tree of the repository the package belongs to, or
	/// the empty string when it belongs to none. `/` separators.
	pub Repository:String,

	/// Package-relative files the capture hashes, and the absolute lockfile
	/// when one was found.
	pub Files:Vec<String>,

	/// Package-relative directories the capture hashes through.
	pub Directories:Vec<String>,

	/// Environment names the capture asks for, with who sets each one.
	pub Environment:Vec<Environment::Struct>,

	/// Absolute repository paths whose movement changes the revision, with `/`
	/// separators.
	pub References:Vec<String>,

	/// The absolute path of the workspace lockfile, when one exists, with `/`
	/// separators.
	pub Lock:Option<String>,

	/// Absolute paths whose absence is part of the identity: creating one of
	/// them changes the build. `/` separators.
	pub Absent:Vec<String>,
}

/// One absolute path as identity text: `/` separators on every platform.
fn Slashed(At:&Path) -> String { At.to_string_lossy().replace('\\', "/") }

/// The inventory of the package the caller names.
///
/// # Errors
///
/// Returns `Err` when the package directory or one of its entries cannot be
/// read.
pub fn Fn(Package:&Path) -> super::Error::Result::Type<Struct> {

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

	let (Lock, Absent) = Lockfile(Package);

	let Entries = std::fs::read_dir(Package).map_err(|Each| {
		super::Error::Enum::IO(format!("{}: {Each}", Package.display()))
	})?;

	let mut Root:Vec<(String, bool)> = Vec::new();

	for Each in Entries {
		// An entry that cannot be read is a failure, not an omission: dropping
		// it would produce an inventory that claims to describe a directory it
		// could only partly see.
		let Each = Each.map_err(|Cause| {
			super::Error::Enum::IO(format!("{}: {Cause}", Package.display()))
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
				References.push(Slashed(&At.join(Each)));
			}
		},

		None => {},
	}

	Ok(Struct {
		Absent,
		Directories,
		Environment:vec![
			Variable("TARGET", Class::Enum::Cargo),
			Variable("HOST", Class::Enum::Cargo),
			Variable("PROFILE", Class::Enum::Cargo),
			Variable("OPT_LEVEL", Class::Enum::Cargo),
			Variable("DEBUG", Class::Enum::Cargo),
			Variable("CARGO_CFG_PANIC", Class::Enum::Cargo),
			Variable("CARGO_CFG_TARGET_FEATURE", Class::Enum::Cargo),
			Variable("CARGO_ENCODED_RUSTFLAGS", Class::Enum::External),
			Variable("RUSTFLAGS", Class::Enum::External),
			Variable("RUSTC", Class::Enum::External),
		],
		Files,
		Lock,
		Package:Slashed(Package),
		References,
		Repository:M!(Workdir.map(|Each| Slashed(&Each)) |> Default),
	})
}

/// One declared environment name, with the class that says who sets it.
fn Variable(Name:&str, Class:Class::Enum) -> Environment::Struct {

	Environment::Struct { Class, Name:Name.to_string() }
}

/// The nearest lockfile above the package, and every path probed without one.
///
/// The absent paths are part of the declaration rather than a second list:
/// creating one of them is a change to the resolution, so the identity that
/// stated its absence is no longer the identity of the build. The directive
/// writer does not watch them, because Cargo reruns forever on a declared path
/// that does not exist.
fn Lockfile(Package:&Path) -> (Option<String>, Vec<String>) {

	let mut At = Package.to_path_buf();

	let mut Absent:Vec<String> = Vec::new();

	loop {
		let Lock = At.join("Cargo.lock");

		match Lock.is_file() {
			true => return (Some(Slashed(&Lock)), Absent),

			false => Absent.push(Slashed(&Lock)),
		}

		match At.pop() {
			true => {},

			false => return (None, Absent),
		}
	}
}
