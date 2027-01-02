//! # Hosted::File::Writes::CopyChanged: stream a file over a target only when bytes differ
//!
//! ## Contract
//!
//! - `Fn(<From>, <To>) -> Result<bool, Fault>`: copies `<From>` to `<To>` in
//!   bounded chunks when their bytes differ; creates `<To>`'s parent directory,
//!   writes through `Hosted::File::Writes::WriteAtomicStream` (unique sibling
//!   temporary, atomic rename) and returns `true` when the target changed and
//!   `false` when the target already holds the identical bytes (left untouched,
//!   mtime preserved). An unreadable or absent target counts as different. An
//!   existing target keeps its own permissions (`WriteAtomicStream` rule); a
//!   newly created target receives the source file's permissions, matching
//!   `std::fs::copy` for new files.
//! - `Text(<From>, <To>) -> Result<bool, Fault>`: the same copy, additionally
//!   validating that `<From>` is UTF-8 in streaming chunks (multi-byte
//!   sequences split across chunks are carried, never decoded lossily); invalid
//!   UTF-8 is `Fault::Not_Utf8` and leaves `<To>` untouched. The copied bytes
//!   are identical to `Fn` (no newline or encoding change).
//! - Comparison and copy are bounded (`CHUNK_BYTES` chunks): neither file is
//!   ever loaded whole. A source open/read failure is `Fault::Read`, a
//!   destination write/replace failure is `Fault::Write` carrying the
//!   `WriteAtomicStream` message.
//! - `MUST` remove its temporary on every failure and leave the target
//!   untouched until the source was validated and fully copied.
//!
//! ## Limits
//!
//! - A differing target reads the source twice (bounded compare pass, then
//!   bounded copy pass); an identical target reads both files once.
//! - Same temporary/replace semantics as `WriteAtomicStream` (no fsync; a
//!   failed replace after removing the target can leave `<To>` absent).

/// Chunk size of the bounded comparison and copy.
const CHUNK_BYTES: usize = 64 * 1024;

/// Sentinel carried by a UTF-8 validation read error so the copy pass can
/// classify the failure as `Fault::Not_Utf8` instead of `Fault::Write`.
const UTF8_SENTINEL: &str = "land.copy-changed: invalid UTF-8: ";

/// One refused copy-if-changed operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
	/// The source file could not be opened or read.
	Read { Path: PathBuf, Why: String },

	/// The source file is not valid UTF-8 (`Text` only).
	Not_Utf8 { Path: PathBuf, Why: String },

	/// The destination could not be written or replaced.
	Write { Path: PathBuf, Why: String },
}

impl std::fmt::Display for Fault {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Fault::Read { Path, Why } => {
				write!(Formatter, "read {}: {Why}", Path.display())
			},

			Fault::Not_Utf8 { Path, Why } => {
				write!(Formatter, "{}: not UTF-8: {Why}", Path.display())
			},

			Fault::Write { Path, Why } => {
				write!(Formatter, "write {}: {Why}", Path.display())
			},
		}
	}
}

/// Copy `From` to `To` when their bytes differ, streaming in bounded chunks.
pub fn Fn(From: &Path, To: &Path) -> Result<bool, Fault> {
	Copy(From, To, false)
}

/// Copy `From` to `To` when their bytes differ, refusing non-UTF-8 sources.
pub fn Text(From: &Path, To: &Path) -> Result<bool, Fault> {
	Copy(From, To, true)
}

fn Copy(From: &Path, To: &Path, Utf8: bool) -> Result<bool, Fault> {
	if Same(From, To, Utf8)? {
		return Ok(false);
	}

	let Source_Permissions =
		std::fs::metadata(From).ok().map(|Meta| Meta.permissions());

	let Target_Existed = To.exists();

	let File = std::fs::File::open(From).map_err(|Why| {
		Fault::Read { Path: From.to_path_buf(), Why: Why.to_string() }
	})?;

	let mut Reader =
		Copy_Reader { Inner: File, Utf8: Utf8.then(Utf8_Stream::New) };

	match crate::File::Writes::WriteAtomicStream::Fn(To, &mut Reader) {
		Ok(_) => {
			if !Target_Existed {
				if let Some(Permissions) = Source_Permissions {
					std::fs::set_permissions(To, Permissions).map_err(
						|Why| {
							Fault::Write {
								Path: To.to_path_buf(),

								Why: format!("set permissions: {Why}"),
							}
						},
					)?;
				}
			}

			Ok(true)
		},

		Err(Why) => {
			if let Some(At) = Why.find(UTF8_SENTINEL) {
				return Err(Fault::Not_Utf8 {
					Path: From.to_path_buf(),

					Why: Why[At + UTF8_SENTINEL.len()..].to_string(),
				});
			}

			Err(Fault::Write { Path: To.to_path_buf(), Why })
		},
	}
}

/// Whether `From` and `To` hold identical bytes, validating `From` as UTF-8
/// while it is compared when `Utf8` is set.
fn Same(From: &Path, To: &Path, Utf8: bool) -> Result<bool, Fault> {
	let mut Source = std::fs::File::open(From).map_err(|Why| {
		Fault::Read { Path: From.to_path_buf(), Why: Why.to_string() }
	})?;

	let mut Target = match std::fs::File::open(To) {
		Ok(File) => File,

		Err(_) => return Ok(false),
	};

	let mut Source_Buffer = vec![0u8; CHUNK_BYTES];

	let mut Target_Buffer = vec![0u8; CHUNK_BYTES];

	let mut Validator = Utf8_Stream::New();

	loop {
		let Read = Fill(&mut Source, &mut Source_Buffer).map_err(|Why| {
			Fault::Read { Path: From.to_path_buf(), Why: Why.to_string() }
		})?;

		let Target_Read = match Fill(&mut Target, &mut Target_Buffer) {
			Ok(Read) => Read,

			Err(_) => return Ok(false),
		};

		if Utf8 && Read > 0 {
			Validator.Feed(&Source_Buffer[..Read]).map_err(|Why| {
				Fault::Not_Utf8 { Path: From.to_path_buf(), Why }
			})?;
		}

		if Read != Target_Read
			|| Source_Buffer[..Read] != Target_Buffer[..Target_Read]
		{
			return Ok(false);
		}

		if Read == 0 {
			if Utf8 {
				Validator.Finish().map_err(|Why| {
					Fault::Not_Utf8 { Path: From.to_path_buf(), Why }
				})?;
			}

			return Ok(true);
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

/// Incremental UTF-8 validation over arbitrary chunk boundaries; the error
/// text matches `std::str::Utf8Error`'s display with the absolute byte index.
struct Utf8_Stream {
	Carry: Vec<u8>,

	Validated: usize,
}

impl Utf8_Stream {
	fn New() -> Self { Utf8_Stream { Carry: Vec::new(), Validated: 0 } }

	fn Feed(&mut self, Chunk: &[u8]) -> Result<(), String> {
		let mut Combined = Vec::with_capacity(self.Carry.len() + Chunk.len());

		Combined.extend_from_slice(&self.Carry);

		Combined.extend_from_slice(Chunk);

		match std::str::from_utf8(&Combined) {
			Ok(_) => {
				self.Validated += Combined.len();

				self.Carry.clear();

				Ok(())
			},

			Err(Why) => {
				if let Some(Length) = Why.error_len() {
					Err(format!(
						"invalid utf-8 sequence of {Length} bytes from index {}",
						self.Validated + Why.valid_up_to()
					))
				} else {
					let Valid = Why.valid_up_to();

					self.Validated += Valid;

					self.Carry = Combined[Valid..].to_vec();

					Ok(())
				}
			},
		}
	}

	fn Finish(&self) -> Result<(), String> {
		if self.Carry.is_empty() {
			Ok(())
		} else {
			Err(format!(
				"incomplete utf-8 byte sequence from index {}",
				self.Validated
			))
		}
	}
}

/// Source reader that validates UTF-8 while the atomic copy streams it.
struct Copy_Reader {
	Inner: std::fs::File,

	Utf8: Option<Utf8_Stream>,
}

impl std::io::Read for Copy_Reader {
	fn read(&mut self, Buffer: &mut [u8]) -> std::io::Result<usize> {
		let Read = std::io::Read::read(&mut self.Inner, Buffer)?;

		if let Some(Utf8) = self.Utf8.as_mut() {
			let Checked = if Read > 0 {
				Utf8.Feed(&Buffer[..Read])
			} else {
				Utf8.Finish()
			};

			if let Err(Why) = Checked {
				return Err(std::io::Error::new(
					std::io::ErrorKind::InvalidData,
					format!("{UTF8_SENTINEL}{Why}"),
				));
			}
		}

		Ok(Read)
	}
}

use std::path::{Path, PathBuf};
