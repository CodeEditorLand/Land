//! # Hosted::File::Port::Entry_Kind: what one path names
//!
//! ## Contract
//!
//! - `PortEntry_Kind`: `File`, `Directory`, `Symbolic_Link` and `Unknown`.
//! - `As_Str(&self) -> &'static str` returns the canonical lowercase spelling.
//! - `From_File_Type(&std::fs::FileType) -> Self` maps an OS file type without
//!   following symlinks: a symbolic link is `Symbolic_Link` before directory
//!   and file are checked.
//!
//! ## Limits
//!
//! - Does not carry target type for a followed symbolic link; `Metadata`
//!   carries `Symlink` separately.

/// The kind of one filesystem entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PortEntry_Kind {

	/// A regular file.
	File,

	/// A directory.
	Directory,

	/// A symbolic link, not followed.
	Symbolic_Link,

	/// Anything else, or an entry whose type could not be read.
	Unknown,
}

impl PortEntry_Kind {

	/// The canonical lowercase spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::File => "file",

			Self::Directory => "directory",

			Self::Symbolic_Link => "symbolic_link",

			Self::Unknown => "unknown",
		}
	}

	/// Maps an OS file type without following symbolic links.
	pub fn From_File_Type(File_Type:&std::fs::FileType) -> Self {
		if File_Type.is_symlink() {
			Self::Symbolic_Link
		} else if File_Type.is_dir() {
			Self::Directory
		} else if File_Type.is_file() {
			Self::File
		} else {
			Self::Unknown
		}
	}
}
