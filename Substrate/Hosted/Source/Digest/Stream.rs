//! # Hosted::Digest::Stream: incremental SHA-256 over ordered chunks
//!
//! ## Contract
//!
//! - `Struct::New() -> Struct`: an empty SHA-256 stream.
//! - `Struct::Update(<Bytes>) -> &mut Struct`: hashes the next chunk in order.
//! - `Struct::Finish() -> String`: consumes the stream and returns the
//!   lowercase SHA-256 hex digest of every chunk passed to `Update`, equal to
//!   `super::Bytes::Fn` over the concatenated bytes.
//! - `Read(<Path>) -> io::Result<(String, u64)>`: streams one file through a
//!   bounded chunk buffer into one SHA-256 stream and returns the lowercase hex
//!   digest and byte length, identical to `super::Bytes::Fn` over the raw file
//!   bytes; it never loads the whole file into memory.
//! - `Read_Into(<Path>, <&mut Struct>) -> io::Result<u64>`: streams one file's
//!   raw bytes into a caller-owned stream (for length-prefixed framing hashers)
//!   in the same bounded chunks and returns the byte count; it never buffers the
//!   file whole.
//! - `Writer::New()` / `Writer::Finish()` is an `io::Write` adapter that hashes
//!   every written chunk, so serializers can write straight into the digest
//!   without an intermediate buffer; its digest equals `Bytes::Fn` over the
//!   same bytes.
//! - `Reader::New(<Source>)` wraps any `io::Read` and hashes every chunk it
//!   yields; `Finish()` returns the lowercase digest and total bytes read,
//!   equal to `Bytes::Fn` over the bytes read, so a copy can hash while it
//!   streams without a second pass or a whole-file buffer.
//! - `MUST` produce the same text for the same byte sequence regardless of how
//!   the bytes were split across `Update`/`Write` calls.
//!
//! ## Limits
//!
//! - SHA-256 only, unkeyed and unsalted; SHA-512 and HMAC callers keep their
//!   own hasher and pass the result through `crate::Hex::Fn`.
//! - `Read` hashes raw bytes only; it does not validate UTF-8 or parse.

use sha2::Digest as _;

/// Chunk size of the streaming file reader.
const CHUNK_BYTES:usize = 64 * 1024;

/// Incremental SHA-256 hasher.
pub struct Struct {
	Inner:sha2::Sha256,
}

impl Struct {
	/// An empty SHA-256 stream.
	pub fn New() -> Self { Self { Inner:sha2::Sha256::new() } }

	/// Hash the next chunk in order.
	pub fn Update(&mut self, Bytes:&[u8]) -> &mut Self {
		self.Inner.update(Bytes);

		self
	}

	/// Consume the stream and return its lowercase SHA-256 hex digest.
	pub fn Finish(self) -> String { crate::Hex::Fn(&self.Inner.finalize()) }
}

impl Default for Struct {
	fn default() -> Self { Self::New() }
}

/// Lowercase SHA-256 hex digest and byte length of one file, streamed in
/// bounded chunks.
pub fn Read(Path:&Path) -> io::Result<(String, u64)> {
	let mut File = std::fs::File::open(Path)?;

	let mut Stream = Struct::New();

	let mut Buffer = vec![0u8; CHUNK_BYTES];

	let mut Total = 0u64;

	loop {
		let Read = match std::io::Read::read(&mut File, &mut Buffer) {
			Ok(Read) => Read,

			Err(Why) if Why.kind() == io::ErrorKind::Interrupted => continue,

			Err(Why) => return Err(Why),
		};

		if Read == 0 {
			break;
		}

		Stream.Update(&Buffer[..Read]);

		Total += Read as u64;
	}

	Ok((Stream.Finish(), Total))
}

/// Stream one file's raw bytes into `Stream` in bounded chunks; returns the
/// byte count.
pub fn Read_Into(Path:&Path, Stream:&mut Struct) -> io::Result<u64> {
	let mut File = std::fs::File::open(Path)?;

	let mut Buffer = vec![0u8; CHUNK_BYTES];

	let mut Total = 0u64;

	loop {
		let Read = match std::io::Read::read(&mut File, &mut Buffer) {
			Ok(Read) => Read,

			Err(Why) if Why.kind() == io::ErrorKind::Interrupted => continue,

			Err(Why) => return Err(Why),
		};

		if Read == 0 {
			break;
		}

		Stream.Update(&Buffer[..Read]);

		Total += Read as u64;
	}

	Ok(Total)
}

/// An `io::Write` adapter that hashes every written chunk.
pub struct Writer {
	Inner:Struct,
}

impl Writer {
	/// An empty hashing writer.
	pub fn New() -> Self { Writer { Inner:Struct::New() } }

	/// Consume the writer and return its lowercase SHA-256 hex digest.
	pub fn Finish(self) -> String { self.Inner.Finish() }
}

impl Default for Writer {
	fn default() -> Self { Self::New() }
}

impl io::Write for Writer {
	fn write(&mut self, Bytes:&[u8]) -> io::Result<usize> {
		self.Inner.Update(Bytes);

		Ok(Bytes.len())
	}

	fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

/// A hashing `io::Read` adapter that updates one SHA-256 stream.
pub struct Reader<Source:io::Read> {
	Inner:Source,

	Stream:Struct,

	Bytes:u64,
}

impl<Source:io::Read> Reader<Source> {
	/// Wrap `Inner` so every read chunk is hashed.
	pub fn New(Inner:Source) -> Self {
		Reader { Inner, Stream:Struct::New(), Bytes:0 }
	}

	/// Consume the reader and return its lowercase digest and bytes read.
	pub fn Finish(self) -> (String, u64) {
		(self.Stream.Finish(), self.Bytes)
	}
}

impl<Source:io::Read> io::Read for Reader<Source> {
	fn read(&mut self, Buffer:&mut [u8]) -> io::Result<usize> {
		let Read = io::Read::read(&mut self.Inner, Buffer)?;

		if Read > 0 {
			self.Stream.Update(&Buffer[..Read]);

			self.Bytes += Read as u64;
		}

		Ok(Read)
	}
}

use std::{io, path::Path};
