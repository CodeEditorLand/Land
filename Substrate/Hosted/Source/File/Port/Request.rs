//! # Hosted::File::Port::Request: the typed file-operation request
//!
//! ## Contract
//!
//! - `PortRequestEnum` is the one request type every adapter executes: `Read`,
//!   `Write`, `Stat`, `Read_Directory`, `Atomic_Replace`, `Glob`, `Canonical`,
//!   `Exists`, `Create_Directory`, `Delete`, `Rename` and `Copy`.
//! - `Kind(&self) -> Kind::Enum` names the operation.
//! - `Path(&self) -> &Path` returns the primary path for single-path operations
//!   and the source path for `Rename`/`Copy`.
//!
//! ## Limits
//!
//! - Paths are plain `PathBuf`; scheme or authority handling stays with the
//!   consumer that chooses the adapter.

/// One typed file operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PortRequestEnum {
	/// Read the whole file as bytes.
	Read(PathBuf),

	/// Create or overwrite a file directly.
	Write {
		/// The target path.
		Path: PathBuf,

		/// The bytes to write.
		Bytes: Vec<u8>,
	},

	/// Read metadata for a path.
	Stat(PathBuf),

	/// Read metadata for a path without following a symbolic link.
	Link_Stat(PathBuf),

	/// List the direct entries of a directory.
	Read_Directory(PathBuf),

	/// Replace a file through a sibling temporary and a rename.
	Atomic_Replace {
		/// The target path.
		Path: PathBuf,

		/// The bytes to write.
		Bytes: Vec<u8>,
	},

	/// Match paths below a root against a `/`-separated glob pattern.
	Glob {
		/// The directory to walk.
		Root: PathBuf,

		/// The glob pattern (`**` spans segments; `*`, `?` and `\` work
		/// within a segment).
		Pattern: String,
	},

	/// Resolve a path to its canonical form.
	Canonical(PathBuf),

	/// Probe whether a path exists.
	Exists(PathBuf),

	/// Create a directory, recursively when requested.
	Create_Directory {
		/// The directory to create.
		Path: PathBuf,

		/// Whether missing parents are created too.
		Recursive: bool,
	},

	/// Remove a file or directory.
	Delete {
		/// The path to remove.
		Path: PathBuf,

		/// Whether a non-empty directory is removed recursively.
		Recursive: bool,
	},

	/// Rename a file or directory.
	Rename {
		/// The existing path.
		Source: PathBuf,

		/// The new path.
		Destination: PathBuf,

		/// Whether an existing destination is replaced.
		Overwrite: bool,
	},

	/// Copy a file or directory.
	Copy {
		/// The existing path.
		Source: PathBuf,

		/// The new path.
		Destination: PathBuf,

		/// Whether an existing destination is replaced.
		Overwrite: bool,
	},
}

impl PortRequestEnum {
	/// The operation this request names.
	pub fn Kind(&self) -> Kind {
		match self {
			Self::Read(_) => Kind::Read,

			Self::Write { .. } => Kind::Write,

			Self::Stat(_) => Kind::Stat,

			Self::Link_Stat(_) => Kind::Link_Stat,

			Self::Read_Directory(_) => Kind::Read_Directory,

			Self::Atomic_Replace { .. } => Kind::Atomic_Replace,

			Self::Glob { .. } => Kind::Glob,

			Self::Canonical(_) => Kind::Canonical,

			Self::Exists(_) => Kind::Exists,

			Self::Create_Directory { .. } => Kind::Create_Directory,

			Self::Delete { .. } => Kind::Delete,

			Self::Rename { .. } => Kind::Rename,

			Self::Copy { .. } => Kind::Copy,
		}
	}

	/// The primary path this request names.
	pub fn Path(&self) -> &Path {
		match self {
			Self::Read(Path)
			| Self::Stat(Path)
			| Self::Link_Stat(Path)
			| Self::Read_Directory(Path)
			| Self::Canonical(Path)
			| Self::Exists(Path)
			| Self::Write { Path, .. }
			| Self::Atomic_Replace { Path, .. }
			| Self::Create_Directory { Path, .. }
			| Self::Delete { Path, .. } => Path,

			Self::Glob { Root, .. } => Root,

			Self::Rename { Source, .. } | Self::Copy { Source, .. } => Source,
		}
	}
}

use std::path::{Path, PathBuf};

use super::Kind::PortKindEnum as Kind;
