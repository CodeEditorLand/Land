//! # Hosted::Cache::Object: one content-addressed object store for cache blobs
//!
//! ## Contract
//!
//! - `Directory` (`objects`) and `Trees_Directory` (`trees`) are the two
//!   content-addressed directories below one cache root; every cache stores
//!   verified output bytes or directory manifests there.
//! - `Path(Root, Digest)` / `Tree_Path(Root, Digest)`: the canonical object or
//!   manifest path for a 64-character lower-case hex SHA-256 digest; any
//!   non-canonical digest is refused (`None`).
//! - `Store(Root, Digest, Bytes) -> bool`: refuses a non-canonical digest or
//!   bytes whose SHA-256 differs from `Digest`; an existing verified object is
//!   left untouched (verified by streaming its bytes through
//!   `Hosted::Digest::Stream::Read`); a missing or corrupt object is atomically
//!   replaced through `Hosted::File::Writes::WriteAtomicBytes`.
//! - `Store_Path(Root, Digest, Path) -> bool`: streams the file at `Path` into
//!   the verified object without loading it whole; an existing verified object
//!   is left untouched after the source digest is re-streamed, otherwise the
//!   file is copied through `Hosted::Digest::Stream::Reader` into
//!   `Hosted::File::Writes::WriteAtomicStream` and an object whose copied bytes no
//!   longer hash to `Digest` is removed.
//! - `Read(Root, Digest) -> Option<Vec<u8>>`: reads and re-verifies the
//!   SHA-256; a missing, unreadable or corrupt object is `None` (always a cache
//!   miss).
//! - `Matches(Root, Digest) -> bool`: whether `Root/objects/<Digest>` exists
//!   and verifies to `Digest`, checked by streaming the object bytes through
//!   `Hosted::Digest::Stream::Read` without loading the whole object.
//! - `Store_Tree` / `Read_Tree`: the same verified storage for directory
//!   manifest bytes under `trees/`.
//! - `Sweep(Root, Referenced, Grace)` / `Sweep_Trees`: remove canonical files
//!   no digest in `Referenced` names once their modification age is at least
//!   `Grace`, plus stale atomic-write temp files older than `Grace`;
//!   non-canonical names and referenced files are never touched; returns the
//!   `Swept` breakdown (`Objects` canonical removals, `Temps` temp removals).
//! - `Sweep_In(Root, Directory, Referenced, Grace)`: the one sweep
//!   implementation for any content directory (`objects`, `trees`).
//! - `Sweep_Temps(Root, Grace)`: remove stale atomic-write temp files directly
//!   inside `Root`.
//!
//! ## Limits
//!
//! - Content addressing only: the store never deletes a referenced object and
//!   never interprets the bytes; directory manifests are stored as raw bytes.
//! - Sweeping is best effort and caller-locked; a concurrent writer's fresh
//!   object or temp file is protected by `Grace`.

use std::{
	path::{Path, PathBuf},
	time::Duration,
};

use bbtree::unsync::BBTreeSet;

/// Directory below a cache root holding content-addressed output objects.
pub const Directory: &str = "objects";

/// Directory below a cache root holding content-addressed tree manifests.
pub const Trees_Directory: &str = "trees";

/// What one content-directory sweep removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Swept {
	/// Canonical unreferenced object files removed.
	pub Objects: u64,

	/// Stale atomic-write temp files removed.
	pub Temps: u64,
}

impl Swept {
	/// Total files removed.
	pub fn Total(&self) -> u64 { self.Objects.saturating_add(self.Temps) }
}

/// The object path for `Digest` below `Root/objects`.
pub fn Path(Root: &Path, Digest: &str) -> Option<PathBuf> {
	Path_In(Root, Directory, Digest)
}

/// The tree-manifest path for `Digest` below `Root/trees`.
pub fn Tree_Path(Root: &Path, Digest: &str) -> Option<PathBuf> {
	Path_In(Root, Trees_Directory, Digest)
}

/// The content path for `Digest` below `Root/Directory`; refuses a
/// non-canonical digest.
pub fn Path_In(
	Root: &Path,

	Directory_Name: &str,

	Digest: &str,
) -> Option<PathBuf> {
	crate::Digest::Is_Canonical::Fn(Digest)
		.then(|| Root.join(Directory_Name).join(Digest))
}

/// Store `Bytes` under `Digest` in `Root/objects`.
pub fn Store(Root: &Path, Digest: &str, Bytes: &[u8]) -> bool {
	Store_In(Root, Directory, Digest, Bytes)
}

/// Store `Bytes` under `Digest` in `Root/trees`.
pub fn Store_Tree(Root: &Path, Digest: &str, Bytes: &[u8]) -> bool {
	Store_In(Root, Trees_Directory, Digest, Bytes)
}

/// Store `Bytes` under `Digest` in `Root/Directory`, healing a corrupt or
/// missing object and leaving a verified object untouched.
pub fn Store_In(
	Root: &Path,

	Directory_Name: &str,

	Digest: &str,

	Bytes: &[u8],
) -> bool {
	let Some(At) = Path_In(Root, Directory_Name, Digest) else {
		return false;
	};

	if crate::Digest::Bytes::Fn(Bytes) != Digest {
		return false;
	}

	if let Ok((Existing, _)) = crate::Digest::Stream::Read(&At) {
		if Existing == Digest {
			return true;
		}
	}

	crate::File::Writes::WriteAtomicBytes::Fn(&At, Bytes).is_ok()
}

/// Store the file at `Source` as the verified content-addressed object
/// `Digest` without loading the file whole; an existing verified object is
/// left untouched after the source digest is re-streamed.
pub fn Store_Path(Root: &Path, Digest: &str, Source: &Path) -> bool {
	let Some(At) = Path(Root, Digest) else {
		return false;
	};

	if crate::Digest::Stream::Read(&At)
		.map(|(SHA, _)| SHA == Digest)
		.unwrap_or(false)
	{
		return crate::Digest::Stream::Read(Source)
			.map(|(SHA, _)| SHA == Digest)
			.unwrap_or(false);
	}

	let Ok(File) = std::fs::File::open(Source) else {
		return false;
	};

	let mut Reader = crate::Digest::Stream::Reader::New(File);

	if crate::File::Writes::WriteAtomicStream::Fn(&At, &mut Reader).is_err() {
		return false;
	}

	let (Stored, _) = Reader.Finish();

	if Stored != Digest {
		let _ = std::fs::remove_file(&At);

		return false;
	}

	true
}

/// Read the verified bytes of `Digest` from `Root/objects`.
pub fn Read(Root: &Path, Digest: &str) -> Option<Vec<u8>> {
	Read_In(Root, Directory, Digest)
}

/// Read the verified bytes of `Digest` from `Root/trees`.
pub fn Read_Tree(Root: &Path, Digest: &str) -> Option<Vec<u8>> {
	Read_In(Root, Trees_Directory, Digest)
}

/// Read `Digest` from `Root/Directory`; a missing or corrupt object is `None`.
pub fn Read_In(
	Root: &Path,

	Directory_Name: &str,

	Digest: &str,
) -> Option<Vec<u8>> {
	let At = Path_In(Root, Directory_Name, Digest)?;

	let Bytes = std::fs::read(At).ok()?;

	(crate::Digest::Bytes::Fn(&Bytes) == Digest).then_some(Bytes)
}

/// Whether `Root/objects/<Digest>` exists and verifies to `Digest`.
pub fn Matches(Root: &Path, Digest: &str) -> bool {
	let Some(At) = Path(Root, Digest) else {
		return false;
	};

	match crate::Digest::Stream::Read(&At) {
		Ok((Existing, _)) => Existing == Digest,

		Err(_) => false,
	}
}

/// Remove unreferenced canonical objects and stale atomic-write temp files
/// below `Root/objects` once older than `Grace`.
pub fn Sweep(
	Root: &Path,

	Referenced: &BBTreeSet<String>,

	Grace: Duration,
) -> Swept {
	Sweep_In(Root, Directory, Referenced, Grace)
}

/// Remove unreferenced canonical tree manifests and stale atomic-write temp
/// files below `Root/trees` once older than `Grace`.
pub fn Sweep_Trees(
	Root: &Path,

	Referenced: &BBTreeSet<String>,

	Grace: Duration,
) -> Swept {
	Sweep_In(Root, Trees_Directory, Referenced, Grace)
}

/// Remove unreferenced canonical files and stale atomic-write temp files in
/// one content directory; non-canonical names are never touched.
pub fn Sweep_In(
	Root: &Path,

	Directory_Name: &str,

	Referenced: &BBTreeSet<String>,

	Grace: Duration,
) -> Swept {
	let mut Out = Swept::default();

	let Ok(Entries) = std::fs::read_dir(Root.join(Directory_Name)) else {
		return Out;
	};

	for Each in Entries.flatten() {
		let Name = Each.file_name();

		let Some(Name) = Name.to_str() else {
			continue;
		};

		let Stale_Temp = crate::File::Writes::WriteAtomicStream::Is_Temp(Name);

		let Canonical = crate::Digest::Is_Canonical::Fn(Name);

		if !Stale_Temp && !Canonical {
			continue;
		}

		if Canonical && Referenced.contains(Name) {
			continue;
		}

		if !Older_Than(&Each.path(), Grace) {
			continue;
		}

		if std::fs::remove_file(Each.path()).is_ok() {
			if Stale_Temp {
				Out.Temps = Out.Temps.saturating_add(1);
			} else {
				Out.Objects = Out.Objects.saturating_add(1);
			}
		}
	}

	Out
}

/// Remove stale atomic-write temp files directly inside `Root`.
pub fn Sweep_Temps(Root: &Path, Grace: Duration) -> u64 {
	let Ok(Entries) = std::fs::read_dir(Root) else {
		return 0;
	};

	let mut Removed = 0u64;

	for Each in Entries.flatten() {
		let Name = Each.file_name();

		if !crate::File::Writes::WriteAtomicStream::Is_Temp(&Name.to_string_lossy()) {
			continue;
		}

		if Older_Than(&Each.path(), Grace)
			&& std::fs::remove_file(Each.path()).is_ok()
		{
			Removed = Removed.saturating_add(1);
		}
	}

	Removed
}

/// Whether `At` was modified at least `Grace` ago.
pub(super) fn Older_Than(At: &Path, Grace: Duration) -> bool {
	std::fs::metadata(At)
		.ok()
		.and_then(|Meta| Meta.modified().ok())
		.and_then(|Time| {
			crate::Time::System_Clock::System_Clock::System_Time_Now()
				.duration_since(Time)
				.ok()
		})
		.map(|Age| Age >= Grace)
		.unwrap_or(false)
}

#[cfg(test)]
mod Tests {
	use super::{Matches, Read, Store_Path};

	fn Write_File(At: &std::path::Path, Bytes: &[u8]) {
		std::fs::write(At, Bytes).expect("write fixture file");
	}

	#[test]
	fn Store_Verified_Object_From_Path() {
		let Root =
			TestSupport::Scratch::Dir::Fn("hosted-cache-object", "store-path");

		let Cache = Root.join("cache");

		let Source = Root.join("source.bin");

		let Bytes: Vec<u8> =
			(0..200_000u32).map(|Each| (Each % 251) as u8).collect();

		Write_File(&Source, &Bytes);

		let Digest = crate::Digest::Bytes::Fn(&Bytes);

		assert!(Store_Path(&Cache, &Digest, &Source));

		assert_eq!(Read(&Cache, &Digest), Some(Bytes));

		assert!(Matches(&Cache, &Digest));

		TestSupport::Scratch::Clean::Fn(&Root);
	}

	#[test]
	fn Heal_Corrupt_Object_And_Reject_Mismatched_Source() {
		let Root = TestSupport::Scratch::Dir::Fn(
			"hosted-cache-object",
			"store-path-heal",
		);

		let Cache = Root.join("cache");

		let Source = Root.join("source.bin");

		let Bytes = b"verified object bytes".repeat(64);

		Write_File(&Source, &Bytes);

		let Digest = crate::Digest::Bytes::Fn(&Bytes);

		let Object =
			super::Path(&Cache, &Digest).expect("canonical object path");

		if let Some(Parent) = Object.parent() {
			std::fs::create_dir_all(Parent).expect("create objects directory");
		}

		Write_File(&Object, b"corrupt object");

		assert!(Store_Path(&Cache, &Digest, &Source));

		assert_eq!(Read(&Cache, &Digest), Some(Bytes.clone()));

		let Other = Root.join("other.bin");

		Write_File(&Other, b"different source bytes");

		assert!(!Store_Path(&Cache, &Digest, &Other));

		assert_eq!(Read(&Cache, &Digest), Some(Bytes.clone()));

		let Missing = Root.join("missing.bin");

		let Missing_Digest = crate::Digest::Bytes::Fn(b"missing source bytes");

		assert!(!Store_Path(&Cache, &Missing_Digest, &Missing));

		assert_eq!(Read(&Cache, &Missing_Digest), None);

		assert!(!Store_Path(&Cache, &Missing_Digest, &Other));

		assert_eq!(Read(&Cache, &Missing_Digest), None);

		TestSupport::Scratch::Clean::Fn(&Root);
	}

	#[test]
	fn Read_Verified_Bytes_And_Reject_Corrupt_Object() {
		let Root =
			TestSupport::Scratch::Dir::Fn("hosted-cache-object", "read-in");

		let Cache = Root.join("cache");

		let Bytes = b"content addressed object".repeat(32);

		let Digest = crate::Digest::Bytes::Fn(&Bytes);

		assert!(super::Store(&Cache, &Digest, &Bytes));

		assert_eq!(Read(&Cache, &Digest), Some(Bytes.clone()));

		let Object =
			super::Path(&Cache, &Digest).expect("canonical object path");

		Write_File(&Object, b"corrupt object");

		assert_eq!(Read(&Cache, &Digest), None);

		assert!(!Matches(&Cache, &Digest));

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}
