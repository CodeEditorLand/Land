//! # Hosted::File::Port::Kind: the closed file-operation vocabulary
//!
//! ## Contract
//!
//! - `PortKindEnum` names every operation of the typed file-operation port: `Read`,
//!   `Write`, `Stat`, `Read_Directory`, `Atomic_Replace`, `Glob`, `Canonical`,
//!   `Exists`, `Create_Directory`, `Delete`, `Rename` and `Copy`.
//! - `As_Str(&self) -> &'static str` returns the canonical lowercase spelling
//!   used in diagnostics and error messages.
//! - `From_Str(&str) -> Option<Self>` maps the canonical spellings back.
//!
//! ## Limits
//!
//! - No wire encoding: transports that cross a process boundary own their own
//!   method names.

/// One typed file operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PortKindEnum {

	/// Read the whole file as bytes.
	Read,

	/// Create or overwrite a file directly.
	Write,

	/// Read metadata for a path.
	Stat,

	/// Read metadata for a path without following a symbolic link.
	Link_Stat,

	/// List the direct entries of a directory.
	Read_Directory,

	/// Replace a file through a sibling temporary and a rename.
	Atomic_Replace,

	/// Match paths below a root against a `/`-separated glob pattern.
	Glob,

	/// Resolve a path to its canonical form.
	Canonical,

	/// Probe whether a path exists.
	Exists,

	/// Create a directory, recursively when requested.
	Create_Directory,

	/// Remove a file or directory.
	Delete,

	/// Rename a file or directory.
	Rename,

	/// Copy a file or directory.
	Copy,
}

impl PortKindEnum {

	/// The canonical lowercase spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::Read => "read",

			Self::Write => "write",

			Self::Stat => "stat",

			Self::Link_Stat => "link_stat",

			Self::Read_Directory => "read_directory",

			Self::Atomic_Replace => "atomic_replace",

			Self::Glob => "glob",

			Self::Canonical => "canonical",

			Self::Exists => "exists",

			Self::Create_Directory => "create_directory",

			Self::Delete => "delete",

			Self::Rename => "rename",

			Self::Copy => "copy",
		}
	}

	/// Maps a canonical lowercase spelling back to the operation.
	pub fn From_Str(Text:&str) -> Option<Self> {
		match Text {
			"read" => Some(Self::Read),

			"write" => Some(Self::Write),

			"stat" => Some(Self::Stat),

			"link_stat" => Some(Self::Link_Stat),

			"read_directory" => Some(Self::Read_Directory),

			"atomic_replace" => Some(Self::Atomic_Replace),

			"glob" => Some(Self::Glob),

			"canonical" => Some(Self::Canonical),

			"exists" => Some(Self::Exists),

			"create_directory" => Some(Self::Create_Directory),

			"delete" => Some(Self::Delete),

			"rename" => Some(Self::Rename),

			"copy" => Some(Self::Copy),

			_ => None,
		}
	}
}
