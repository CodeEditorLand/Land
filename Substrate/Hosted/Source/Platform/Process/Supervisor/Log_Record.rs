//! # Hosted::Platform::Process::Supervisor::LogRecord: correlated log records and line splitting
//!
//! ## Contract
//!
//! - `Log_Stream::{Stdout, Stderr}`: which pipe produced the line; `Label()`
//!   returns `"stdout"` or `"stderr"`.
//! - `Log_Record`: one complete line tagged with the child `Name`, the stable
//!   `Correlation` (`<Name>#g<Generation>`), the direct child `PID`, the spawn
//!   `Generation`, the `Stream`, a per-attempt monotonic `Sequence` and the
//!   decoded `Line` without its trailing `\n` / `\r\n`.
//! - `Push_Log_Chunk(&mut Pending, Chunk, Limit) -> Vec<String>`: appends the
//!   chunk to the pending buffer and returns every complete line; a trailing
//!   partial line stays in `Pending`. A line longer than `Limit` bytes is
//!   flushed as a bounded record instead of growing without bound.
//! - `Flush_Log_Pending(&mut Pending) -> Option<String>`: returns the final
//!   partial line at end of stream.
//! - Decoding is lossy UTF-8 (`String::from_utf8_lossy`), matching the existing
//!   per-line forwarders.
//!
//! ## Limits
//!
//! - Chunk boundaries are not line boundaries; callers keep one `Pending`
//!   buffer per stream.
//! - `Limit` zero disables the long-line flush; the supervisor always passes
//!   its 1 MiB bound.

/// One standard stream of a supervised child.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Log_Stream {

	/// Standard output.
	Stdout,

	/// Standard error.
	Stderr,
}

impl Log_Stream {

	/// Stable lowercase label for log prefixes and records.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Stdout => "stdout",

			Self::Stderr => "stderr",
		}
	}
}

/// One correlated log line from a supervised child.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Log_Record {

	/// Stable child identity.
	pub Name:String,

	/// Correlation key `<Name>#g<Generation>` for this child generation.
	pub Correlation:String,

	/// Direct child process ID that produced the line.
	pub PID:u32,

	/// Monotonic spawn generation of this named child.
	pub Generation:u32,

	/// Stream the line arrived on.
	pub Stream:Log_Stream,

	/// Per-attempt monotonic sequence number, starting at 1.
	pub Sequence:u64,

	/// Decoded line without the trailing line break.
	pub Line:String,
}

/// Appends `Chunk` to `Pending` and returns every complete line.
pub(crate) fn Push_Log_Chunk(
	Pending:&mut Vec<u8>,

	Chunk:&[u8],

	Limit:usize,
) -> Vec<String> {

	let mut Lines = Vec::new();

	Pending.extend_from_slice(Chunk);

	loop {
		if let Some(Position) = Pending.iter().position(|Byte| *Byte == b'\n') {
			let mut Line:Vec<u8> = Pending.drain(..=Position).collect();

			Line.pop();

			if Line.last() == Some(&b'\r') {
				Line.pop();
			}

			Lines.push(String::from_utf8_lossy(&Line).into_owned());
		} else if Limit > 0 && Pending.len() >= Limit {
			let Line:Vec<u8> = Pending.drain(..).collect();

			Lines.push(String::from_utf8_lossy(&Line).into_owned());
		} else {
			break;
		}
	}

	Lines
}

/// Returns the final partial line at end of stream, if any.
pub(crate) fn Flush_Log_Pending(Pending:&mut Vec<u8>) -> Option<String> {

	if Pending.is_empty() {
		return None;
	}

	let Line:Vec<u8> = Pending.drain(..).collect();

	Some(String::from_utf8_lossy(&Line).into_owned())
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Push_Log_Chunk_Splits_On_LF_Strips_CRLF_And_Keeps_Partial() {
		let mut Pending = Vec::new();

		assert_eq!(
			Push_Log_Chunk(&mut Pending, b"first\r\nsec", 1024),

			vec![String::from("first")]
		);

		assert_eq!(Pending, b"sec");

		assert_eq!(
			Push_Log_Chunk(&mut Pending, b"ond\n\nlast", 1024),

			vec![String::from("second"), String::new()]
		);

		assert_eq!(Pending, b"last");

		assert_eq!(Flush_Log_Pending(&mut Pending), Some(String::from("last")));

		assert!(Pending.is_empty());

		assert_eq!(Flush_Log_Pending(&mut Pending), None);
	}

	#[test]
	fn Push_Log_Chunk_Bounds_A_Line_Without_A_Terminator() {
		let mut Pending = Vec::new();

		assert_eq!(
			Push_Log_Chunk(&mut Pending, b"abcdef", 4),

			vec![String::from("abcd")]
		);

		assert_eq!(Pending, b"ef");

		assert_eq!(
			Push_Log_Chunk(&mut Pending, b"gh\n", 4),

			vec![String::from("efgh")]
		);

		assert!(Pending.is_empty());
	}

	#[test]
	fn Push_Log_Chunk_Decodes_Invalid_UTF8_Lossily() {
		let mut Pending = Vec::new();

		let Lines = Push_Log_Chunk(&mut Pending, &[0xFF, b'\n'], 1024);

		assert_eq!(Lines.len(), 1);

		assert!(Lines[0].contains('\u{FFFD}'));
	}
}
