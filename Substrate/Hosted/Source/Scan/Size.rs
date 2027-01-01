//! # Hosted::Scan::Size: total bytes of a file or a tree
//!
//! ## Contract
//!
//! - `Bytes(At) -> io::Result<u64>`: the byte length of a regular file or the
//!   recursive sum of every regular file below a directory, following symbolic
//!   links (`metadata` semantics); a missing or unreadable root is an I/O error
//!   and unreadable entries below it contribute zero.
//! - `MUST` walk through the shared `Hosted::Scan::Files` owner rather than a
//!   local `read_dir` recursion.
//!
//! ## Limits
//!
//! - File sizes come from `metadata` after the listing; a concurrent change
//!   between listing and measuring yields the newer size, never a wrong total.

/// Total bytes of a file or a tree.
pub fn Bytes(At: &std::path::Path) -> std::io::Result<u64> {
	let Meta = std::fs::metadata(At)?;

	if Meta.is_file() {
		return Ok(Meta.len());
	}

	let _ = std::fs::read_dir(At)?;

	let Options = super::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	let mut Total = 0u64;

	for File in super::Files::Fn(At, &Options) {
		if let Ok(Meta) = std::fs::metadata(&File) {
			Total += Meta.len();
		}
	}

	Ok(Total)
}
