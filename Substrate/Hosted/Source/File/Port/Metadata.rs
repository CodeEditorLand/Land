//! # Hosted::File::Port::Metadata: adapter-independent file metadata
//!
//! ## Contract
//!
//! - `PortMetadataRow` carries `Kind`, `Symlink`, `Size`, `Creation`,
//!   `Modification` and `Read_Only`.
//! - `From_Std(&std::fs::Metadata, Symlink)` maps an OS metadata record; when
//!   the record is followed metadata and `Symlink` is true, `Kind` is the
//!   target kind and `Symlink` records the link.
//! - `Modified_Millis` and `Created_Millis` return milliseconds since the Unix
//!   epoch, or `0` when the timestamp is unavailable or pre-epoch (the same
//!   fallback the existing Mountain `Stat` encoder uses).
//! - `Is_File` and `Is_Directory` read `Kind`.
//!
//! ## Limits
//!
//! - Does not carry OS permissions bits or ACLs; only `Read_Only`.
//! - The virtual adapter has no clock, so its timestamps are `None`.

/// Adapter-independent metadata for one path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortMetadataRow {
	/// The target kind, or `Symbolic_Link` for an unfollowed link.
	pub Kind: Entry_Kind,

	/// Whether the path itself is a symbolic link.
	pub Symlink: bool,

	/// Size in bytes.
	pub Size: u64,

	/// Creation time when the platform reports one.
	pub Creation: Option<SystemTime>,

	/// Last modification time when the platform reports one.
	pub Modification: Option<SystemTime>,

	/// Whether the file is marked read-only.
	pub Read_Only: bool,
}

impl PortMetadataRow {
	/// Maps OS metadata and a separate symlink flag.
	pub fn From_Std(Metadata: &std::fs::Metadata, Symlink: bool) -> Self {
		let Kind = if Metadata.is_dir() {
			Entry_Kind::Directory
		} else if Metadata.is_file() {
			Entry_Kind::File
		} else if Symlink {
			Entry_Kind::Symbolic_Link
		} else {
			Entry_Kind::Unknown
		};

		Self {
			Kind,

			Symlink,

			Size: Metadata.len(),

			Creation: Metadata.created().ok(),

			Modification: Metadata.modified().ok(),

			Read_Only: Metadata.permissions().readonly(),
		}
	}

	/// Modification time in milliseconds since the Unix epoch, or `0`.
	pub fn Modified_Millis(&self) -> u64 { Millis(self.Modification) }

	/// Creation time in milliseconds since the Unix epoch, or `0`.
	pub fn Created_Millis(&self) -> u64 { Millis(self.Creation) }

	/// Whether the target is a regular file.
	pub fn Is_File(&self) -> bool { self.Kind == Entry_Kind::File }

	/// Whether the target is a directory.
	pub fn Is_Directory(&self) -> bool { self.Kind == Entry_Kind::Directory }
}

fn Millis(Time: Option<SystemTime>) -> u64 {
	Time.and_then(|Each| Each.duration_since(SystemTime::UNIX_EPOCH).ok())
		.map_or(0, |Duration| Duration.as_millis() as u64)
}

use std::time::SystemTime;

use super::Entry_Kind::PortEntry_Kind as Entry_Kind;
