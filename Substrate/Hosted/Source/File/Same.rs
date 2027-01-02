//! # Hosted::File::Writes::Same: bounded chunk comparison of a file against bytes
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> bool`: `true` exactly when the file's raw bytes
//!   equal `Bytes`; a missing, unreadable or differing target answers `false`.
//! - `Files(<Left>, <Right>) -> bool`: `true` exactly when two files hold
//!   identical raw bytes; a missing or unreadable side answers `false`.
//! - `Text(<Path>, <Text>) -> io::Result<bool>`: streams the file in bounded
//!   chunks through UTF-8 validation and SHA-256; `Ok(true)` exactly when the
//!   file holds valid UTF-8 whose bytes equal `Text` (same length and digest),
//!   `Ok(false)` for differing valid UTF-8, and `Err` with the open/read or
//!   invalid-UTF-8 error (a missing path is `NotFound`); never loads the file
//!   whole.
//! - `MUST` compare in bounded chunks and never load either side whole into
//!   memory, so large unchanged artifacts are proven equal without buffering.
//!
//! ## Limits
//!
//! - Reads until the first difference; a target longer than `Bytes` is detected
//!   on the first extra chunk.
//! - A transient read error answers `false`, so the caller replaces the target.
//! - `Text` compares content by SHA-256 digest and byte length and requires
//!   valid UTF-8; invalid UTF-8 refuses with the `read_to_string` error text.

/// Whether `Path` currently holds exactly `Bytes`, compared in bounded chunks.
pub fn Fn(Path: &Path, Bytes: &[u8]) -> bool {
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

/// Whether `Path` holds valid UTF-8 text equal to `Text`, streamed in bounded
/// chunks; a missing path returns the open `NotFound` error, another read
/// error or invalid UTF-8 returns its error, and differing valid text answers
/// `Ok(false)`.
pub fn Text(Path: &Path, Text: &str) -> std::io::Result<bool> {
	let (Digest, Length) = crate::Digest::Stream::Read_Text(Path)?;

	Ok(Length == Text.len() as u64
		&& Digest == crate::Digest::Bytes::Fn(Text.as_bytes()))
}

/// Whether two files hold identical bytes, compared in bounded chunks; a
/// missing or unreadable side answers `false`.
pub fn Files(Left: &Path, Right: &Path) -> bool {
	let (Ok(mut Left_File), Ok(mut Right_File)) =
		(std::fs::File::open(Left), std::fs::File::open(Right))
	else {
		return false;
	};

	let mut Left_Buffer = [0u8; 8192];

	let mut Right_Buffer = [0u8; 8192];

	loop {
		let Left_Read = match Fill(&mut Left_File, &mut Left_Buffer) {
			Ok(Read) => Read,

			Err(_) => return false,
		};

		let Right_Read = match Fill(&mut Right_File, &mut Right_Buffer) {
			Ok(Read) => Read,

			Err(_) => return false,
		};

		if Left_Read != Right_Read
			|| Left_Buffer[..Left_Read] != Right_Buffer[..Right_Read]
		{
			return false;
		}

		if Left_Read == 0 {
			return true;
		}
	}
}

/// Fill `Buffer` from `File` up to its length or EOF, retrying interrupted
/// reads.
fn Fill(File: &mut std::fs::File, Buffer: &mut [u8]) -> std::io::Result<usize> {
	let mut Offset = 0usize;

	while Offset < Buffer.len() {
		match std::io::Read::read(File, &mut Buffer[Offset..]) {
			Ok(0) => break,

			Ok(Read) => Offset += Read,

			Err(Why) if Why.kind() == std::io::ErrorKind::Interrupted => {
				continue;
			},

			Err(Why) => return Err(Why),
		}
	}

	Ok(Offset)
}

use std::path::Path;
