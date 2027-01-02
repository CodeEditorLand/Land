//! # Hosted::File::Port::Error: the typed file-operation error taxonomy
//!
//! ## Contract
//!
//! - `PortErrorEnum` is the closed error type of every adapter: `Not_Found`,
//!   `Permission_Denied`, `Already_Exists`, `Not_A_Directory`,
//!   `Is_A_Directory`, `IO`, `Invalid_Path`, `Not_Supported`, `Remote` and
//!   `Unexpected_Response`.
//! - `Code(&self) -> &'static str` maps every variant to its stable
//!   `Hosted::ErrorTaxonomy` code (`common.filesystem.not-found`,
//!   `common.filesystem.permission-denied`, `common.filesystem.already-exists`,
//!   `common.filesystem.not-directory`, `common.filesystem.is-directory`,
//!   `common.filesystem.io`, `common.argument.invalid`,
//!   `common.feature.unavailable`, `common.ipc.failed` and
//!   `common.internal.unknown`).
//! - `From_IO(Error, Path, Operation)` maps the OS error kind to the matching
//!   typed variant and keeps every other kind as `IO` naming the operation.
//! - `Path(&self) -> Option<&Path>` exposes the path the error names, when one
//!   exists.
//!
//! ## Limits
//!
//! - Does not construct `Hosted::ErrorTaxonomy::Entry::Struct` values; callers
//!   that need the full descriptor look up `Code` through
//!   `ErrorTaxonomy::Lookup::Find::Fn`.
//! - `Not_Supported` and `Remote` are classified as feature/IPC failures
//!   because the taxonomy has no dedicated provider-capability category.

/// One typed file-operation failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PortErrorEnum {
	/// The path does not exist.
	Not_Found(PathBuf),

	/// The operation was refused by the OS permission model.
	Permission_Denied {
		/// The path the operation touched.
		Path: PathBuf,

		/// The OS or provider reason.
		Reason: String,
	},

	/// The path already exists and the operation refused to replace it.
	Already_Exists(PathBuf),

	/// A directory was expected and the path is not one.
	Not_A_Directory(PathBuf),

	/// A file was expected and the path is a directory.
	Is_A_Directory(PathBuf),

	/// Any other I/O failure.
	IO {
		/// The path the operation touched.
		Path: PathBuf,

		/// The formatted OS or adapter description.
		Description: String,
	},

	/// The path is syntactically unusable by this adapter.
	Invalid_Path {
		/// The rejected path.
		Path: PathBuf,

		/// Why the path was rejected.
		Reason: String,
	},

	/// The adapter does not implement the operation.
	Not_Supported {
		/// The refused operation.
		Operation: Operation,

		/// Why the operation is unavailable.
		Reason: String,
	},

	/// A remote transport failed or returned a provider error.
	Remote {
		/// The operation that failed.
		Operation: Operation,

		/// The remote error text.
		Description: String,
	},

	/// The adapter returned a response shape the operation does not produce.
	Unexpected_Response {
		/// The operation that produced the response.
		Operation: Operation,

		/// The expected response shape.
		Expected: &'static str,
	},
}

impl PortErrorEnum {
	/// The stable `Hosted::ErrorTaxonomy` code for this error.
	pub fn Code(&self) -> &'static str {
		match self {
			Self::Not_Found(_) => "common.filesystem.not-found",

			Self::Permission_Denied { .. } => {
				"common.filesystem.permission-denied"
			},

			Self::Already_Exists(_) => "common.filesystem.already-exists",

			Self::Not_A_Directory(_) => "common.filesystem.not-directory",

			Self::Is_A_Directory(_) => "common.filesystem.is-directory",

			Self::IO { .. } => "common.filesystem.io",

			Self::Invalid_Path { .. } => "common.argument.invalid",

			Self::Not_Supported { .. } => "common.feature.unavailable",

			Self::Remote { .. } => "common.ipc.failed",

			Self::Unexpected_Response { .. } => "common.internal.unknown",
		}
	}

	/// The path the error names, when one exists.
	pub fn Path(&self) -> Option<&Path> {
		match self {
			Self::Not_Found(Path)
			| Self::Already_Exists(Path)
			| Self::Not_A_Directory(Path)
			| Self::Is_A_Directory(Path)
			| Self::Permission_Denied { Path, .. }
			| Self::IO { Path, .. }
			| Self::Invalid_Path { Path, .. } => Some(Path.as_path()),

			Self::Not_Supported { .. }
			| Self::Remote { .. }
			| Self::Unexpected_Response { .. } => None,
		}
	}

	/// Maps one OS error to the typed taxonomy.
	pub fn From_IO(
		Error: &std::io::Error,

		Path: &Path,

		Operation: Operation,
	) -> Self {
		match Error.kind() {
			std::io::ErrorKind::NotFound => Self::Not_Found(Path.to_path_buf()),

			std::io::ErrorKind::PermissionDenied => {
				Self::Permission_Denied {
					Path: Path.to_path_buf(),

					Reason: Error.to_string(),
				}
			},

			std::io::ErrorKind::AlreadyExists => {
				Self::Already_Exists(Path.to_path_buf())
			},

			std::io::ErrorKind::NotADirectory => {
				Self::Not_A_Directory(Path.to_path_buf())
			},

			std::io::ErrorKind::IsADirectory => {
				Self::Is_A_Directory(Path.to_path_buf())
			},

			_ => {
				Self::IO {
					Path: Path.to_path_buf(),

					Description: format!(
						"Operation '{}' failed: {}",
						Operation.As_Str(),
						Error
					),
				}
			},
		}
	}
}

impl std::fmt::Display for PortErrorEnum {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Not_Found(Path) => {
				write!(Formatter, "Resource not found: {}", Path.display())
			},

			Self::Permission_Denied { Path, Reason } => {
				write!(
					Formatter,
					"Permission denied for operation on '{}': {}",
					Path.display(),
					Reason
				)
			},

			Self::Already_Exists(Path) => {
				write!(Formatter, "Resource already exists: {}", Path.display())
			},

			Self::Not_A_Directory(Path) => {
				write!(Formatter, "Path is not a directory: {}", Path.display())
			},

			Self::Is_A_Directory(Path) => {
				write!(
					Formatter,
					"Path is a directory (expected a file): {}",
					Path.display()
				)
			},

			Self::IO { Path, Description } => {
				write!(
					Formatter,
					"FileSystem I/O error for '{}': {}",
					Path.display(),
					Description
				)
			},

			Self::Invalid_Path { Path, Reason } => {
				write!(
					Formatter,
					"Invalid path '{}': {}",
					Path.display(),
					Reason
				)
			},

			Self::Not_Supported { Operation, Reason } => {
				write!(
					Formatter,
					"Operation '{}' is not supported: {}",
					Operation.As_Str(),
					Reason
				)
			},

			Self::Remote { Operation, Description } => {
				write!(
					Formatter,
					"Remote operation '{}' failed: {}",
					Operation.As_Str(),
					Description
				)
			},

			Self::Unexpected_Response { Operation, Expected } => {
				write!(
					Formatter,
					"Operation '{}' returned an unexpected response; expected {}",
					Operation.As_Str(),
					Expected
				)
			},
		}
	}
}

impl std::error::Error for PortErrorEnum {}

use std::path::{Path, PathBuf};

use super::Kind::PortKindEnum as Operation;
