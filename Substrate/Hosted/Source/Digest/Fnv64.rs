//! # Hosted::Digest::Fnv64: FNV-1a 64-bit digest
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: returns the lowercase 16-character hex FNV-1a
//!   64-bit digest of `Bytes` (offset basis `0xcbf29ce484222325`, prime
//!   `0x00000100000001b3`).
//! - `Value::Fn(<Bytes>) -> u64`: the raw 64-bit FNV-1a value (the same hash
//!   `Fn` formats as hex) for numeric consumers such as projection
//!   fingerprints.
//! - `Struct::New()` / `Struct::Update(<Bytes>)` / `Struct::Finish()` and
//!   `Read_Into(<Path>, <&mut Struct>) -> io::Result<u64>` stream ordered
//!   chunks and files in bounded chunks, equal to `Fn` over the concatenated
//!   bytes; `Format(<u64>) -> String` formats the same lowercase hex.
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Non-cryptographic: use `Digest::Bytes` (SHA-256) for integrity or
//!   provenance. This is the one FNV-1a 64-bit owner for value identities and
//!   cache keys.

/// Format one raw FNV-1a 64-bit value as lowercase 16-character hex.
pub fn Format(Value: u64) -> String { format!("{:016x}", Value) }

/// Lowercase 16-character FNV-1a 64-bit hex digest of `Bytes`.
pub fn Fn(Bytes: &[u8]) -> String { Format(Value::Fn(Bytes)) }

/// Stream one file's raw bytes into `Stream` in bounded chunks; returns the
/// byte count.
pub fn Read_Into(
	Path: &Path,

	Stream: &mut Fnv64ValueRow,
) -> std::io::Result<u64> {
	crate::Digest::Stream::Read_Chunks(Path, |Chunk| {
		Stream.Update(Chunk);

		Ok(())
	})
}

pub use Value::Fnv64ValueRow;

pub mod Value;

use std::path::Path;
