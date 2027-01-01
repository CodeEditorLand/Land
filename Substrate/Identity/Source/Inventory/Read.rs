//! # Identity::Inventory::Read: the inputs a build declares it read
//!
//! ## Contract
//!
//! - `Fn(<Package>) -> Error::Result::ErrorResultType<Struct>`: read the
//!   package root, skip git-ignored entries, probe the nearest lockfile above
//!   the package, record the repository revision references `HEAD`, `refs` and
//!   `packed-refs` and declare the fixed environment names.
//! - `MUST NOT` record `.git/index`: staging changes only the index and the
//!   snapshot value hashes the resolved commit and working-tree bytes, so
//!   watching the index reruns every build script on `git add` without changing
//!   the identity.
//! - `MUST` record only repository reference paths that exist: Cargo treats a
//!   watched missing path as stale on every build, so an absent `packed-refs`
//!   would rerun every build script on every build.
//! - `MUST` record only semantic package-root entries: authored source and
//!   configuration, not VCS/editor metadata, documentation, tests,
//!   generated/cache trees or platform payload directories. The snapshot hashes
//!   the same semantic entries, so the watched list and the hashed list stay
//!   one list.
//! - `MUST` declare the lockfile once: in `Files` when found or in `Absent`
//!   when absent.
//! - `MUST` keep package files relative to the package and only the lockfile
//!   absolute.
//! - Absolute paths stored in the inventory (`Package`, `Repository`, `Lock`,
//!   `References`, `Absent`) MUST use `/` separators (mechanism: `Slashed`).
//! - `MUST` record an empty `Repository` when the package belongs to no
//!   repository (mechanism: `Default` fallback).
//! - Refuses an unreadable package directory or entry (mechanism: `Result` with
//!   `Error::IdentityErrorEnum::IO`).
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
pub fn Fn(
	Package: &Path,
) -> super::super::Error::Result::ErrorResultType<IdentityInventory> {
	let mut Files: Vec<String> = Vec::new();

	let mut Directories: Vec<String> = Vec::new();

	let mut References: Vec<String> = Vec::new();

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
		super::super::Error::IdentityErrorEnum::IO(format!(
			"{}: {Each}",
			Package.display()
		))
	})?;

	let mut Root: Vec<(String, bool)> = Vec::new();

	for Each in Entries {
		// An entry that cannot be read is a failure, not an omission: dropping
		// it would produce an inventory that claims to describe a directory it
		// could only partly see.
		let Each = Each.map_err(|Cause| {
			super::super::Error::IdentityErrorEnum::IO(format!(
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

		if !Semantic_Entry(&Name, Each.path().is_dir()) {
			continue;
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

			for Each in ["HEAD", "refs", "packed-refs"] {
				let Reference = At.join(Each);

				// Cargo treats a watched missing path as stale on every build:
				// a fresh repository without `packed-refs` would rerun every
				// build script on every build. Only existing references are
				// watched; creating `packed-refs` later only repacks refs whose
				// movement is already watched through `HEAD` and `refs`.
				if !Reference.exists() {
					continue;
				}

				References.push(Slashed::Fn(&Reference));
			}
		},

		None => {},
	}

	Ok(IdentityInventory {
		Absent,
		Directories,
		Environment: vec![
			super::Variable::Fn("TARGET", Class::InventoryClass::Cargo),
			super::Variable::Fn("HOST", Class::InventoryClass::Cargo),
			super::Variable::Fn("PROFILE", Class::InventoryClass::Cargo),
			super::Variable::Fn("OPT_LEVEL", Class::InventoryClass::Cargo),
			super::Variable::Fn("DEBUG", Class::InventoryClass::Cargo),
			super::Variable::Fn(
				"CARGO_CFG_PANIC",
				Class::InventoryClass::Cargo,
			),
			super::Variable::Fn(
				"CARGO_CFG_TARGET_FEATURE",
				Class::InventoryClass::Cargo,
			),
			super::Variable::Fn(
				"CARGO_ENCODED_RUSTFLAGS",
				Class::InventoryClass::External,
			),
			super::Variable::Fn("RUSTFLAGS", Class::InventoryClass::External),
			super::Variable::Fn("RUSTC", Class::InventoryClass::External),
		],
		Files,
		Lock,
		Package: Slashed::Fn(Package),
		References,
		Repository: M!(Workdir.map(|Each| Slashed::Fn(&Each)) |> Default),
	})
}

use std::path::{Path, PathBuf};

use super::{Class, Environment, IdentityInventory, Slashed};

/// Package-root directories that are not semantic build inputs: VCS/editor
/// metadata, documentation, tests, generated/cache trees and platform payload
/// directories. They are neither watched nor hashed into the revision.
const EXCLUDED_DIRECTORIES: &[&str] = &[
	".cargo",
	".github",
	".idea",
	".inspections",
	".notes",
	".turbo",
	".vscode",
	"Binary",
	"Candidate",
	"Documentation",
	"Generated",
	"Model",
	"Proposal",
	"Target",
	"Temporary",
	"Test",
	"TypeScript",
	"gen",
	"node_modules",
	"target",
	"tests",
];

/// Package-root files that are not semantic build inputs: repository/package
/// metadata and human documentation.
const EXCLUDED_FILES: &[&str] = &[
	".gitattributes",
	".gitignore",
	".gitmodules",
	".npmignore",
	".npmrc",
	"CHANGELOG.md",
	"CODE_OF_CONDUCT.md",
	"CONTRIBUTING.md",
	"Cache.json",
	"Entitlements.plist",
	"Info.plist",
	"LICENSE",
	"Mountain.key.pub",
	"README.md",
	"SECURITY.md",
	"gcm-output.txt",
	"package.json",
	"prepublishOnly.sh",
	"vitest.config.ts",
	"wrangler.toml",
];

/// Whether one package-root entry is a semantic build input.
fn Semantic_Entry(Name: &str, IsDir: bool) -> bool {
	if Name == ".git" {
		return false;
	}

	if IsDir {
		return !EXCLUDED_DIRECTORIES.contains(&Name) && !Target_Triple(Name);
	}

	!EXCLUDED_FILES.contains(&Name)
		&& !Name.starts_with("tsconfig")
		&& !Name.starts_with("app-icon")
		&& !Name.starts_with("tauri.")
}

/// Whether a directory name is a platform target triple payload directory
/// (for example `x86_64-pc-windows-msvc`).
fn Target_Triple(Name: &str) -> bool {
	let mut Parts = Name.split('-');

	let First = Parts.next().unwrap_or("");

	matches!(First, "aarch64" | "armv7" | "i686" | "x86_64" | "wasm32")
		&& Parts.count() >= 2
}
