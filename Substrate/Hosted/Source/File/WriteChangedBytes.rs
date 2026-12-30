//! # Hosted::File::WriteChangedBytes: write bytes atomically and report change
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> Result<bool, String>`: creates parent directories
//!   and writes `Bytes` to `Path` through `Hosted::File::WriteAtomicBytes::Fn`
//!   (unique sibling temporary + rename) when they differ; answers whether the
//!   file changed.
//! - `MUST` compare the existing bytes in bounded chunks before writing and
//!   skip the write when they equal `Bytes` (mechanism: the streaming
//!   `Same::Fn` early return), so a large unchanged target is never buffered
//!   whole in memory; `WriteChanged::Fn` delegates here.
//!
//! ## Limits
//!
//! - Creates parent directories even when the parent is the current directory
//!   (skips an empty parent).
//! - Error text names the path or parent directory.

/// Creates parent directories and writes `Bytes` to `Path` when they differ;
/// answers whether the file changed.
pub fn Fn(Path:&Path, Bytes:&[u8]) -> Result<bool, String> {

	if Same(Path, Bytes) {
		return Ok(false);
	}

	super::WriteAtomicBytes::Fn(Path, Bytes)?;

	Ok(true)
}

/// Whether `Path` currently holds exactly `Bytes`, compared in bounded
/// chunks; a missing, unreadable or differing target answers `false`.
fn Same(Path:&Path, Bytes:&[u8]) -> bool {

	let Ok(mut File) = std::fs::File::open(Path) else {
		return false;
	};

	let mut Buffer = [0u8; 8192];

	let mut Offset = 0usize;

	loop {
		match std::io::Read::read(&mut File, &mut Buffer) {
			Ok(0) => {
				return Offset == Bytes.len();
			},

			Ok(Read) => {
				if Offset + Read > Bytes.len()

					|| &Bytes[Offset..Offset + Read] != &Buffer[..Read]
				{
					return false;
				}

				Offset += Read;
			},

			Err(_) => {
				return false;
			},
		}
	}
}

use std::path::Path;
