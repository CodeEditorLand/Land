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
//!   in the same bounded chunks and returns the byte count; it never buffers
//!   the file whole.
//! - `Read_Chunks(<Path>, <Sink>) -> io::Result<u64>`: streams one file's raw
//!   bytes in bounded chunks into a fallible sink and returns the byte count;
//!   it never buffers the file whole.
//! - `Read_Text(<Path>) -> io::Result<(String, u64)>`: streams one UTF-8 text
//!   file through SHA-256 in bounded chunks while validating UTF-8 across chunk
//!   boundaries and returns the lowercase digest and byte length; valid text
//!   equals `Bytes::Fn` over its bytes and invalid UTF-8 is refused with
//!   `InvalidData` ("stream did not contain valid UTF-8") like
//!   `std::fs::read_to_string`; it never buffers the file whole.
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
//!   `Read_Text` validates UTF-8 but does not parse.

use sha2::Digest as _;

/// Chunk size of the streaming file reader.
const CHUNK_BYTES: usize = 64 * 1024;

/// Incremental SHA-256 hasher.
pub struct DigestStream {
	Inner: sha2::Sha256,
}

impl DigestStream {
	/// An empty SHA-256 stream.
	pub fn New() -> Self { Self { Inner: sha2::Sha256::new() } }

	/// Hash the next chunk in order.
	pub fn Update(&mut self, Bytes: &[u8]) -> &mut Self {
		self.Inner.update(Bytes);

		self
	}

	/// Consume the stream and return its lowercase SHA-256 hex digest.
	pub fn Finish(self) -> String { crate::Hex::Fn(&self.Inner.finalize()) }
}

impl Default for DigestStream {
	fn default() -> Self { Self::New() }
}

/// Lowercase SHA-256 hex digest and byte length of one file, streamed in
/// bounded chunks.
pub fn Read(Path: &Path) -> io::Result<(String, u64)> {
	let mut Stream = DigestStream::New();

	let Total = Read_Chunks(Path, |Chunk| {
		Stream.Update(Chunk);

		Ok(())
	})?;

	Ok((Stream.Finish(), Total))
}

/// Stream one file's raw bytes in bounded chunks into `Sink`; returns the byte
/// count.
pub fn Read_Chunks<Sink>(Path: &Path, mut Sink: Sink) -> io::Result<u64>
where
	Sink: FnMut(&[u8]) -> io::Result<()>, {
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

		Sink(&Buffer[..Read])?;

		Total += Read as u64;
	}

	Ok(Total)
}

/// Stream one file's raw bytes into `Stream` in bounded chunks; returns the
/// byte count.
pub fn Read_Into(Path: &Path, Stream: &mut DigestStream) -> io::Result<u64> {
	Read_Chunks(Path, |Chunk| {
		Stream.Update(Chunk);

		Ok(())
	})
}

/// Stream one UTF-8 text file through SHA-256 in bounded chunks, validating
/// UTF-8 across chunk boundaries; returns the lowercase hex digest and byte
/// length. Invalid UTF-8 refuses with the same `InvalidData` error text as
/// `std::fs::read_to_string`.
pub fn Read_Text(Path: &Path) -> io::Result<(String, u64)> {
	let mut Stream = DigestStream::New();

	let mut Carry: Vec<u8> = Vec::new();

	let Total = Read_Chunks(Path, |Chunk| {
		Stream.Update(Chunk);

		Validate_Text_Chunk(&mut Carry, Chunk)
	})?;

	if !Carry.is_empty() {
		return Err(Refuse_Invalid_Text());
	}

	Ok((Stream.Finish(), Total))
}

fn Refuse_Invalid_Text() -> io::Error {
	io::Error::new(
		io::ErrorKind::InvalidData,
		"stream did not contain valid UTF-8",
	)
}

fn Validate_Text_Chunk(Carry: &mut Vec<u8>, Chunk: &[u8]) -> io::Result<()> {
	if Carry.is_empty() {
		return Validate_Text_Bytes(Carry, Chunk);
	}

	let mut Joined: Vec<u8> = Vec::with_capacity(Carry.len() + Chunk.len());

	Joined.extend_from_slice(Carry);

	Joined.extend_from_slice(Chunk);

	Carry.clear();

	Validate_Text_Bytes(Carry, &Joined)
}

fn Validate_Text_Bytes(Carry: &mut Vec<u8>, Bytes: &[u8]) -> io::Result<()> {
	match std::str::from_utf8(Bytes) {
		Ok(_) => Ok(()),

		Err(Why) => {
			if Why.error_len().is_some() {
				return Err(Refuse_Invalid_Text());
			}

			let Tail = &Bytes[Why.valid_up_to()..];

			if Tail.len() > 3 {
				return Err(Refuse_Invalid_Text());
			}

			Carry.extend_from_slice(Tail);

			Ok(())
		},
	}
}

/// An `io::Write` adapter that hashes every written chunk.
pub struct Writer {
	Inner: DigestStream,
}

impl Writer {
	/// An empty hashing writer.
	pub fn New() -> Self { Writer { Inner: DigestStream::New() } }

	/// Consume the writer and return its lowercase SHA-256 hex digest.
	pub fn Finish(self) -> String { self.Inner.Finish() }
}

impl Default for Writer {
	fn default() -> Self { Self::New() }
}

impl io::Write for Writer {
	fn write(&mut self, Bytes: &[u8]) -> io::Result<usize> {
		self.Inner.Update(Bytes);

		Ok(Bytes.len())
	}

	fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

/// A hashing `io::Read` adapter that updates one SHA-256 stream.
pub struct Reader<Source: io::Read> {
	Inner: Source,

	Stream: DigestStream,

	Bytes: u64,
}

impl<Source: io::Read> Reader<Source> {
	/// Wrap `Inner` so every read chunk is hashed.
	pub fn New(Inner: Source) -> Self {
		Reader { Inner, Stream: DigestStream::New(), Bytes: 0 }
	}

	/// Consume the reader and return its lowercase digest and bytes read.
	pub fn Finish(self) -> (String, u64) { (self.Stream.Finish(), self.Bytes) }
}

impl<Source: io::Read> io::Read for Reader<Source> {
	fn read(&mut self, Buffer: &mut [u8]) -> io::Result<usize> {
		let Read = io::Read::read(&mut self.Inner, Buffer)?;

		if Read > 0 {
			self.Stream.Update(&Buffer[..Read]);

			self.Bytes += Read as u64;
		}

		Ok(Read)
	}
}

use std::{io, path::Path};
