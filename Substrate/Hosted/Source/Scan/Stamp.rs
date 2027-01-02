//! # Hosted::Scan::Stamp: metadata trust stamp and OS metadata readers
//!
//! ## Contract
//!
//! - `Stamp`: one file's metadata fingerprint: `Size`, `Modified`/
//!   `Modified_Nanos`, `Change`/`Change_Nanos`, `Created`/`Created_Nanos`,
//!   `File_ID`, `Volume`, `Attributes`, `Is_File` and `Trusted`. Every field
//!   participates in the cache signature of the incremental derivation and
//!   scan caches.
//! - `Read(Path) -> io::Result<Stamp>`: read the metadata stamp of one path;
//!   the underlying I/O error is returned unchanged.
//! - Unix: `Modified`/`Change` seconds and nanoseconds from `stat`, `Created`
//!   from the platform creation time when known, inode and device; `Trusted`
//!   is true exactly for a regular file.
//! - Windows: `Modified`/`Created`/`Attributes` from `std::fs::metadata`,
//!   `Change` read through `GetFileInformationByHandleEx(FileBasicInfo)` and
//!   the NTFS file index/volume serial through
//!   `GetFileInformationByHandle`; a non-regular path or a handle whose change
//!   time cannot be read is untrusted and never cached.
//! - Other platforms: untrusted.
//! - `Feed`/`Feed_I64`/`Feed_U32`/`Feed_Stamp`: the one canonical little-endian
//!   stamp feed into `Hosted::Digest::Stream::DigestStream` used by the
//!   incremental fingerprint signature; `Feed_Stamp` writes `Is_File`/`Trusted`
//!   flags, `Size`, `Modified`, `Modified_Nanos`, `Change`, `Change_Nanos`,
//!   `Created`, `Created_Nanos`, `File_ID`, `Volume` and `Attributes` in that
//!   order (`i64` values as `u64` bits, little-endian).
//! - `Hosted::Scan::{File,Tree,Cache}` consume this one stamp owner; the
//!   `Hosted::Derivation::Incremental::Stamp` name is a retained thin alias for
//!   the existing anchor ID.
//!
//! ## Limits
//!
//! - Read-only metadata snapshot; no hashing, caching or trust decision beyond
//!   the per-platform `Trusted` rule.
//! - Filesystems with coarse timestamp granularity can coalesce two same-size
//!   writes into one tick; a writer that can forge every metadata field the OS
//!   exposes can defeat any metadata cache (use derivation `verify`/`off`).

use std::{io, path::Path};

use serde::{Deserialize, Serialize};

/// One file's metadata stamp; every field participates in the cache signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
	/// File size in bytes.
	pub Size: u64,

	/// Modified time: Unix seconds, or Windows FILETIME ticks (100 ns).
	pub Modified: i64,

	/// Modified time nanoseconds (Unix only; zero on Windows).
	pub Modified_Nanos: u32,

	/// Change time: Unix ctime seconds, or Windows change-time FILETIME ticks.
	pub Change: i64,

	/// Change time nanoseconds (Unix only; zero on Windows).
	pub Change_Nanos: u32,

	/// Creation time: Unix seconds when known, or Windows FILETIME ticks.
	pub Created: i64,

	/// Creation time nanoseconds (Unix only; zero on Windows).
	pub Created_Nanos: u32,

	/// Inode number (Unix) or NTFS file index (Windows).
	pub File_ID: u64,

	/// Device id (Unix) or NTFS volume serial (Windows).
	pub Volume: u64,

	/// Mode bits (Unix) or file attributes (Windows).
	pub Attributes: u32,

	/// Whether the path is a regular file.
	pub Is_File: bool,

	/// Whether the change time was read and the stamp may be trusted.
	pub Trusted: bool,
}

impl Stamp {
	/// Read the metadata stamp of one path.
	pub fn Read(Path: &Path) -> io::Result<Stamp> { Stamp_Of(Path) }
}

/// Read the metadata stamp of one path.
#[cfg(unix)]
fn Stamp_Of(Path: &Path) -> io::Result<Stamp> {
	use std::os::unix::fs::MetadataExt;

	let Meta = std::fs::metadata(Path)?;

	let Is_File = Meta.is_file();

	let Created = Meta
		.created()
		.ok()
		.map(crate::Time::Unix_Millis::Fn)
		.map(|Millis| (Millis / 1000) as i64)
		.unwrap_or(0);

	Ok(Stamp {
		Size: Meta.len(),

		Modified: Meta.mtime(),

		Modified_Nanos: Meta.mtime_nsec().max(0) as u32,

		Change: Meta.ctime(),

		Change_Nanos: Meta.ctime_nsec().max(0) as u32,

		Created,

		Created_Nanos: 0,

		File_ID: Meta.ino(),

		Volume: Meta.dev(),

		Attributes: Meta.mode(),

		Is_File,

		Trusted: Is_File,
	})
}

/// Read the Windows change time (FILETIME ticks) of an open file handle.
#[cfg(windows)]
fn Change_Time(File: &std::fs::File) -> Option<i64> {
	use std::os::windows::io::AsRawHandle;

	#[repr(C)]
	struct File_Basic_Info {
		Creation_Time: i64,

		Last_Access_Time: i64,

		Last_Write_Time: i64,

		Change_Time: i64,

		File_Attributes: u32,
	}

	#[link(name = "kernel32")]
	unsafe extern "system" {
		fn GetFileInformationByHandleEx(
			File: *mut std::ffi::c_void,

			Class: u32,

			Buffer: *mut std::ffi::c_void,

			Size: u32,
		) -> i32;
	}

	let mut Info = File_Basic_Info {
		Creation_Time: 0,

		Last_Access_Time: 0,

		Last_Write_Time: 0,

		Change_Time: 0,

		File_Attributes: 0,
	};

	// FileBasicInfo is class 0 in FILE_INFO_BY_HANDLE_CLASS.
	let Succeeded = unsafe {
		GetFileInformationByHandleEx(
			File.as_raw_handle() as *mut std::ffi::c_void,
			0,
			&mut Info as *mut File_Basic_Info as *mut std::ffi::c_void,
			std::mem::size_of::<File_Basic_Info>() as u32,
		)
	};

	(Succeeded != 0).then_some(Info.Change_Time)
}

/// Read the Windows NTFS file index and volume serial of an open file handle.
#[cfg(windows)]
fn File_Identity(File: &std::fs::File) -> Option<(u64, u64)> {
	use std::os::windows::io::AsRawHandle;

	#[repr(C)]
	struct File_Time {
		Low: u32,

		High: u32,
	}

	#[repr(C)]
	struct By_Handle_File_Information {
		Attributes: u32,

		Creation_Time: File_Time,

		Last_Access_Time: File_Time,

		Last_Write_Time: File_Time,

		Volume_Serial_Number: u32,

		Size_High: u32,

		Size_Low: u32,

		Number_Of_Links: u32,

		File_Index_High: u32,

		File_Index_Low: u32,
	}

	#[link(name = "kernel32")]
	unsafe extern "system" {
		fn GetFileInformationByHandle(
			File: *mut std::ffi::c_void,

			Information: *mut By_Handle_File_Information,
		) -> i32;
	}

	let mut Info = By_Handle_File_Information {
		Attributes: 0,

		Creation_Time: File_Time { Low: 0, High: 0 },

		Last_Access_Time: File_Time { Low: 0, High: 0 },

		Last_Write_Time: File_Time { Low: 0, High: 0 },

		Volume_Serial_Number: 0,

		Size_High: 0,

		Size_Low: 0,

		Number_Of_Links: 0,

		File_Index_High: 0,

		File_Index_Low: 0,
	};

	let Succeeded = unsafe {
		GetFileInformationByHandle(
			File.as_raw_handle() as *mut std::ffi::c_void,
			&mut Info,
		)
	};

	(Succeeded != 0).then(|| {
		let File_ID = (u64::from(Info.File_Index_High) << 32)
			| u64::from(Info.File_Index_Low);

		(File_ID, u64::from(Info.Volume_Serial_Number))
	})
}

/// Read the metadata stamp of one path (Windows: includes the NTFS change
/// time and file identity through an open handle).
#[cfg(windows)]
fn Stamp_Of(Path: &Path) -> io::Result<Stamp> {
	use std::os::windows::fs::MetadataExt;

	let Meta = std::fs::metadata(Path)?;

	let Is_File = Meta.is_file();

	let (Change, File_ID, Volume) = if Is_File {
		match std::fs::File::open(Path) {
			Ok(File) => {
				let Change = Change_Time(&File);

				let (File_ID, Volume) = File_Identity(&File).unwrap_or((0, 0));

				(Change, File_ID, Volume)
			},

			Err(_) => (None, 0, 0),
		}
	} else {
		(None, 0, 0)
	};

	Ok(Stamp {
		Size: Meta.file_size(),

		Modified: Meta.last_write_time() as i64,

		Modified_Nanos: 0,

		Change: Change.unwrap_or(0),

		Change_Nanos: 0,

		Created: Meta.creation_time() as i64,

		Created_Nanos: 0,

		File_ID,

		Volume,

		Attributes: Meta.file_attributes(),

		Is_File,

		Trusted: Change.is_some(),
	})
}

/// Read the metadata stamp of one path (other platforms: untrusted).
#[cfg(not(any(unix, windows)))]
fn Stamp_Of(Path: &Path) -> io::Result<Stamp> {
	let Meta = std::fs::metadata(Path)?;

	let (Modified, Modified_Nanos) = Meta
		.modified()
		.ok()
		.map(|Each| {
			let Nanos = crate::Time::Unix_Nanos::Fn(Each);

			((Nanos / 1_000_000_000) as i64, (Nanos % 1_000_000_000) as u32)
		})
		.unwrap_or((0, 0));

	Ok(Stamp {
		Size: Meta.len(),

		Modified,

		Modified_Nanos,

		Change: 0,

		Change_Nanos: 0,

		Created: 0,

		Created_Nanos: 0,

		File_ID: 0,

		Volume: 0,

		Attributes: 0,

		Is_File: Meta.is_file(),

		Trusted: false,
	})
}

/// Feed one little-endian length-prefixed byte part into the signature stream.
pub(crate) fn Feed(Stream: &mut crate::Digest::Stream::DigestStream, Bytes: &[u8]) {
	Stream.Update(&(Bytes.len() as u64).to_le_bytes());

	Stream.Update(Bytes);
}

/// Feed one `i64` as its little-endian `u64` bit pattern.
pub(crate) fn Feed_I64(Stream: &mut crate::Digest::Stream::DigestStream, Value: i64) {
	Stream.Update(&(Value as u64).to_le_bytes());
}

/// Feed one `u32` little-endian.
pub(crate) fn Feed_U32(Stream: &mut crate::Digest::Stream::DigestStream, Value: u32) {
	Stream.Update(&Value.to_le_bytes());
}

/// Feed every stamp field into the signature stream in canonical order.
pub(crate) fn Feed_Stamp(Stream: &mut crate::Digest::Stream::DigestStream, Stamp: &Stamp) {
	Stream.Update(&[u8::from(Stamp.Is_File), u8::from(Stamp.Trusted)]);

	Stream.Update(&Stamp.Size.to_le_bytes());

	Feed_I64(Stream, Stamp.Modified);

	Feed_U32(Stream, Stamp.Modified_Nanos);

	Feed_I64(Stream, Stamp.Change);

	Feed_U32(Stream, Stamp.Change_Nanos);

	Feed_I64(Stream, Stamp.Created);

	Feed_U32(Stream, Stamp.Created_Nanos);

	Stream.Update(&Stamp.File_ID.to_le_bytes());

	Stream.Update(&Stamp.Volume.to_le_bytes());

	Feed_U32(Stream, Stamp.Attributes);
}
