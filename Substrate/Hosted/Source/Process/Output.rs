//! # Hosted::Process::Output: how one child output stream is handled
//!
//! ## Contract
//!
//! - `Capture`: pipe the stream, keep at most `OutputLimit` bytes in the
//!   outcome capture, count every byte and continue draining after the limit.
//! - `Inherit`: leave the stream attached to the parent; the outcome capture
//!   for it stays empty.
//! - `Discard`: pipe and drain the stream, count bytes, keep none.
//! - `Stream(Sender)`: pipe the stream and forward every read chunk to the
//!   caller-owned bounded channel, awaiting capacity; when the receiver is
//!   dropped the stream is still drained and counted. The outcome capture for
//!   it stays empty.
//!
//! ## Limits
//!
//! - Chunks are at most 8 KiB and are not line-buffered.
//! - `Stream` is one sender per stream: pass separate channels for stdout and
//!   stderr when their order matters to the caller.

use tokio::sync::mpsc;

/// Handling mode for one child output stream.
#[derive(Debug, Clone)]
pub enum Output {

	/// Pipe and keep bounded bytes in the outcome.
	Capture,

	/// Leave the stream inherited from the parent process.
	Inherit,

	/// Pipe, drain and count without keeping bytes.
	Discard,

	/// Pipe and forward chunks to a caller-owned bounded channel.
	Stream(mpsc::Sender<Vec<u8>>),
}
