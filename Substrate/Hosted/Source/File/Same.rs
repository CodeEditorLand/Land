//! # Hosted::File::Same: bounded chunk comparison of a file against bytes
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> bool`: `true` exactly when the file's raw bytes
//!   equal `Bytes`; a missing, unreadable or differing target answers `false`.
//! - `Files(<Left>, <Right>) -> bool`: `true` exactly when two files hold
//!   identical raw bytes; a missing or unreadable side answers `false`.
//! - `MUST` compare in bounded chunks and never load either side whole into
//!   memory, so large unchanged artifacts are proven equal without buffering.
//!
//! ## Limits
//!
//! - Reads until the first difference; a target longer than `Bytes` is detected
//!   on the first extra chunk.
//! - A transient read error answers `false`, so the caller replaces the target.

/// Whether `Path` currently holds exactly `Bytes`, compared in bounded chunks.
pub fn Fn(Path:&Path, Bytes:&[u8]) -> bool {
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

/// Whether two files hold identical bytes, compared in bounded chunks; a
/// missing or unreadable side answers `false`.
pub fn Files(Left:&Path, Right:&Path) -> bool {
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
fn Fill(File:&mut std::fs::File, Buffer:&mut [u8]) -> std::io::Result<usize> {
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
